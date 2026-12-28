"""Exercise validation without modifying the active vault, catalog or artist files."""
import json,sys,tempfile,unittest
from pathlib import Path
from unittest.mock import patch
from types import SimpleNamespace
import hearth_refs as r
import hearth_delta as d

class DeltaTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.base=r.refresh()
        assert not cls.base['issues']
        cls.terms=r.read(r.C/'Asset states.json')['assets']
        cls.cards={x['key']:x for x in r.read(r.B/'catalog.json')['cards']}
        cls.states=r.preview_states(cls.terms)
    def changed(self,**kw):
        args=dict(rows=self.base['cards'],contract=self.terms,cards=self.cards,states=self.states,scene=self.base['scene'],files=self.base['snapshot'])
        args.update(kw)
        _,now=d.graph(**args)
        return set(d.affected(now,self.base['keys']))
    def test_shared_and_unrelated(self):
        files=self.base['snapshot'].copy()
        files['assets/models/creatures/wildlife/wildlife.glb']='changed'
        self.assertEqual(self.changed(files=files),{'Hare','Workshop/Parts/bird/bird'})
        self.assertEqual(self.changed(files={**self.base['snapshot'],'vault/Test fixture.md':'a'}),set())
        self.assertEqual(self.changed(files={**self.base['snapshot'],'view.js':'changed'}),set())
        self.assertEqual(self.changed(files={**files,'src/content/library/mod.rs':'changed'}),set(self.terms))
    def test_single_motion(self):
        scene=self.base['scene']
        mutated=dict(scene,motion=dict(scene['motion'],hare='another pose'))
        self.assertEqual(self.changed(scene=mutated),{'Hare'})
    def test_regressed_state(self):
        damaged=dict(self.states,Hare=self.states['Hare'][1:])
        self.assertEqual(self.changed(states=damaged),{'Hare'})
    def test_warm(self):
        with patch.object(r,'build',side_effect=AssertionError('unexpected scan')):
            data=r.refresh()
            self.assertEqual(data['checked'],0)
            self.assertEqual(data['reused'],len(self.terms))
    def test_evidence_and_lesson(self):
        data=self.base
        first=r.search('cat',data,role='riggs')
        self.assertIn('cat.sculta',str(first['memory']).lower())
        keys=dict(data['keys'],Hare='new')
        self.assertNotEqual(first['evidence'],r.search('cat',dict(data,keys=keys),role='riggs')['evidence'])
    def test_reviewed_only(self):
        sys.path.insert(0,str(Path.home()/'.codex/workers'))
        import hearth_lookup as h
        with tempfile.TemporaryDirectory() as td,patch.object(h,'in_project',return_value=True),patch.object(h,'LESSONS',Path(td)),patch.object(d,'RULES',Path(td)):
            entry=dict(key='a'*64,scope=dict(role='riggs',evidence='hash',source=None),reviewed=False,answer=dict(review='Check the shoulder clearance.'))
            h.remember(entry)
            self.assertIsNone(d.reviewed('hash','riggs'))
            entry['reviewed']=True
            h.remember(entry)
            self.assertEqual(d.reviewed('hash','riggs'),entry['answer']['review'])
            self.assertIsNone(d.reviewed('changed','riggs'))
            self.assertIsNone(d.reviewed('hash','patch'))
            original=dict(memory=['a','b'],reviewed='approved',files=['abc'])
            h.brief(original)
            self.assertEqual(original['memory'],['a','b'])
if __name__=='__main__':unittest.main()

