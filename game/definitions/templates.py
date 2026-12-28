"""Compile Workshop inheritance into a single atomic, versioned game snapshot."""
import json
import math
import os
from pathlib import Path
import tempfile
import threading
from datetime import datetime, timezone
from blake3 import blake3

from capabilities import profile, STORAGE

ROOT = Path(__file__).resolve().parent
LIB = Path(os.environ.get("HEARTH_LIBRARY", ROOT.parent / "workshop/library"))
BUILD = LIB / "HearthBuild"
LIVE = LIB / "Game/templates.json"
LOCK = threading.RLock()


def number(lo, hi, desc):
    return dict(type="number", min=lo, max=hi, description=desc)


def flag(desc):
    return dict(type="bool", description=desc)


FIELDS = {
    "carry_rider": flag("Allow new saddle riders. Existing riders can dismount."),
    "accept_feed": flag("Accept apples from residents."),
    "pull_cart": flag("Allow new cart and wagon connections."),
    "tie": flag("Allow tying to a post. Existing tethers can be released."),
    "jump": flag("Enable manual jumps while riding."),
    "mass_kg": number(.001, 50, "Weight per inventory unit in kilograms."),
    "capacity": number(1, 100, "Storage capacity in whole units. Existing contents stay intact."),
    "light_multiplier": number(0, 2, "Lamp brightness multiplier."),
    "mounted_speed_multiplier": number(.5, 1.5, "Mounted horse speed multiplier."),
    "display_name": dict(type="string", description="Build menu name, up to 24 characters. Stable save ID stays unchanged."),
    "build_enabled": flag("Allow selection as a build tool. Existing placements stay in place."),
    "icon_scale": number(.55, 1, "Build menu icon scale relative to its normal size."),
    "sight_multiplier": number(.25, 3, "Resident sight range multiplier."),
    "armor_scale": number(.25, 2, "Worn armor model scale."),
    "wear_outfit": flag("Allow resident outfits."),
    "ride": flag("Allow riding horses."),
    "draft": number(.25, 1.5, "Horse swimming draft in world units."),
    "jump_height": number(.1, 2, "Horse step and jump limit in world units."),
    "climb_limit": number(0, 1.5, "Maximum rise per wildlife step in world units."),
    "step_seconds": number(.25, 3, "Seconds per wildlife step."),
    "roam": flag("Allow independent wildlife movement."),
    "hunger_restore": number(1, 100, "Hunger points restored when eaten."),
}


def validate(field, value):
    spec = FIELDS[field]
    if spec["type"] == "bool":
        ok = type(value) is bool
    elif spec["type"] == "string":
        ok = isinstance(value, str) and 0 < len(value.strip()) <= 24 and value.isprintable() and not set("<>") & set(value)
    else:
        ok = type(value) in (int, float) and spec["min"] <= value <= spec["max"] and math.isfinite(value)
    if not ok or (field == "capacity" and value != int(value)):
        raise ValueError(f"Invalid {field}. {spec['description']}")


def load(path):
    return json.loads(path.read_bytes())


def read(name):
    return json.loads((ROOT / name).read_text(encoding="utf-8-sig"))


# Live field parents. The old behavior simulator does not change play.
PARENTS = {
    "entity": {"build_enabled": True, "icon_scale": 1.0},
    "resident": {"sight_multiplier": 1.0, "armor_scale": 1.0, "wear_outfit": True, "ride": True},
    "wildlife": {"climb_limit": 0.26, "step_seconds": 0.88, "roam": True},
    "horse": {
        "draft": 0.91, "carry_rider": True, "pull_cart": True, "tie": True,
        "accept_feed": True, "jump": True, "jump_height": 1.15, "mounted_speed_multiplier": 1.0,
    },
}
OVERRIDES = {
    "Villager": ("resident", {}),
    "Workshop/Game/assets/goblin": ("resident", {"sight_multiplier": 1.15, "armor_scale": 0.76, "wear_outfit": False}),
    "Workshop/Game/assets/courser": ("horse", {}),
    "Workshop/Game/assets/ashfall": ("horse", {}),
    "Workshop/Game/assets/truffle": ("wildlife", {}),
    "Workshop/Game/assets/morel": ("wildlife", {}),
    "Workshop/Game/assets/dunecoil": ("wildlife", {"climb_limit": 1.0, "step_seconds": 1.55}),
    "Workshop/Game/assets/piplet": ("wildlife", {"step_seconds": 0.68}),
}


def compile_rows(edits):
    cards = {c["key"]: c for c in load(BUILD / "catalog.json")["cards"]}
    visible = read("aliases.json")
    for key in set(cards).difference(alias for ids in visible.values() for alias in ids):
        if key != "Workshop/Game/assets/wildlife" and key not in visible:
            visible[key] = [key]
    states = load(BUILD / "states.json")
    rows = {}

    def add(key, label, parent, defaults, editable=(), resources=None):
        base = rows.get(parent, {})
        values = dict(base.get("values", {}))
        sources = dict(base.get("sources", {}))
        fields = dict(base.get("editable", {}))
        fields.update({f: FIELDS[f] for f in editable})
        local = edits.get(key, {})
        for field, value in local.items():
            if field not in fields:
                raise ValueError(f"Unsupported field {field} on {key}")
            if value == {"inherit": True} and field in base.get("editable", {}):
                continue
            validate(field, value)
        for field, value in {**defaults, **local}.items():
            if value == {"inherit": True}:
                continue
            values[field] = value
            sources[field] = key
        rows[key] = dict(label=label, lineage=base.get("lineage", []) + [key],
                         values=values, sources=sources, overrides=local, editable=fields,
                         resources=resources or {})

    for name, values in PARENTS.items():
        fields = [f for f in values if f in FIELDS and (f != "roam" or name == "wildlife")]
        add(name, name.title(), None if name == "entity" else "entity", values, fields)
    add("edible", "Food", "entity", {"hunger_restore": 30}, ["hunger_restore"])
    add("cart", "Cargo cart", "entity", {"capacity": 4}, ["capacity"])
    add("storage", "Storage furniture", "entity", {"capacity": 32}, ["capacity"])
    add("light", "Light fixture", "entity", {"light_multiplier": 1.0}, ["light_multiplier"])
    capacities = STORAGE
    masses = read("mass.json")
    for key, aliases in visible.items():
        if key not in cards:
            continue
        card = cards[key]
        section, category = card["section"], card["category"]
        if key == "Workshop/Game/assets/goblin":
            category = "People"
        section_id = "section:" + section
        group = section_id + "/" + category
        if section_id not in rows:
            add(section_id, section, "entity", {"section": section})
        if group not in rows:
            add(group, category, "resident" if category == "People" else section_id, {"category": category})
        parent = group
        defaults = {"display_name": card["name"]}
        info = dict(aliases=[k for k in aliases if k != key], model=card.get("file") or "Game assembly",
                    states=[x[0] for x in states.get(key, [])])
        if key in OVERRIDES:
            family, extra = OVERRIDES[key]
            if category != "People":
                parent = family
            defaults.update(extra)
        if key in ("Workshop/Game/assets/coveredwagon", "Workshop/Game/assets/dray"):
            parent = "cart"
            if key.endswith("coveredwagon"):
                defaults["capacity"] = 12
        if key in capacities:
            parent = "storage"
            if capacities[key] != 32:
                defaults["capacity"] = capacities[key]
        if key in ("Lamp", "Lantern"):
            parent = "light"
        if key in ("Pickup Berries", "Pickup Blueberries", "Pickup Blackberries"):
            parent = "edible"
            defaults["hunger_restore"] = 18
        if key == "Pickup Cooked Meat":
            parent = "edible"
            defaults["hunger_restore"] = 90
        if key == "Pickup Bread":
            parent = "edible"
            defaults["hunger_restore"] = 80
        if key in ("Pickup Apple", "Pickup Ration", "Pickup Meat", "Pickup Grain"):
            parent = "edible"
            if key != "Pickup Apple":
                defaults["hunger_restore"] = 65
        editable = ["display_name"]
        if key in masses:
            defaults["mass_kg"] = masses[key]
            editable.append("mass_kg")
        add(key, card["name"], parent, defaults, editable, info)
        rows[key]["profile"] = profile(key, section, category)
    return rows


def current():
    if not LIVE.exists():
        return {}
    doc = load(LIVE)
    if doc.get("version") != 1 or not isinstance(doc.get("overrides"), dict):
        raise ValueError("Cannot read installed template version")
    return doc["overrides"]


def catalog():
    with LOCK:
        return compile_rows(current())


def save(id, changes, *, bundled=False):
    with LOCK:
        edits = {} if bundled else current()
        rows = compile_rows(edits)
        if id not in rows or not isinstance(changes, dict):
            raise ValueError("Unknown template or invalid changes")
        local = edits.setdefault(id, {})
        for field, value in changes.items():
            if field not in rows[id]["editable"]:
                raise ValueError("Read-only field " + field)
            if value is None:
                local.pop(field, None)
            else:
                if value != {"inherit": True}:
                    validate(field, value)
                local[field] = value
        if not local:
            edits.pop(id)
        rows = compile_rows(edits)
        runtime = {}
        for key, row in rows.items():
            if not row["resources"]:
                continue
            vals = {f:row["values"][f] for f in row["editable"]}
            if "display_name" not in row["overrides"]:
                vals.pop("display_name")
            for alias in [key, *row["resources"]["aliases"]]:
                runtime[alias] = vals
        doc = dict(version=1, overrides=edits, runtime=runtime)
        target = ROOT / "defaults.json" if bundled else LIVE
        with tempfile.NamedTemporaryFile(dir=target.parent, delete=False, mode="w", encoding="utf8") as f:
            tmp = Path(f.name)
            json.dump(doc, f, ensure_ascii=False, allow_nan=False)
        try:
            if not bundled:
                proof = dict(status="accepted", target="templates.json", schema=1,
                             blake3=blake3(tmp.read_bytes()).hexdigest(),
                             checked=datetime.now(timezone.utc).isoformat(),
                             fields=sorted(changes), template=id, keys=len(runtime))
                receipt = target.with_name("template-receipt.json")
                with tempfile.NamedTemporaryFile(dir=target.parent, delete=False, mode="w") as meta:
                    json.dump(proof, meta)
                os.replace(meta.name, receipt)
            os.replace(tmp, target)
        finally:
            tmp.unlink(missing_ok=True)
        return rows


if __name__ == "__main__":
    save("entity", {}, bundled=True)
    print(len(save("entity", {})), "templates and cards published")
