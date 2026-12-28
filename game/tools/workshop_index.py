"""Rebuild the local Workshop systems reference. Requires tree-sitter and tree-sitter-rust."""
import json
import os
from pathlib import Path
from tree_sitter import Parser, Language
import tree_sitter_rust

root = Path(__file__).resolve().parent.parent / 'src'
dest = Path(os.environ.get('HEARTH_LIBRARY', Path(__file__).resolve().parent.parent / 'workshop/library')) / 'HearthBuild'
parser = Parser(Language(tree_sitter_rust.language()))
entries = []
def calls(n):
    if n.type == 'call_expression':
        func = n.child_by_field_name('function')
        if func.type == 'generic_function':
            func = func.child_by_field_name('function')
        if func.type == 'field_expression':
            func = func.child_by_field_name('field')
        if func.type == 'scoped_identifier':
            func = func.child_by_field_name('name')
        if func.type in ('identifier', 'field_identifier'):
            yield func.text.decode()
    for child in n.named_children:
        if child.type != 'function_item':
            yield from calls(child)

def visit(n):
    if n.type in ('function_item', 'function_signature_item'):
        name = n.child_by_field_name('name').text.decode()
        prev = n.prev_named_sibling
        test = False
        while prev and prev.type == 'attribute_item':
            test |= prev.text == b'#[test]'
            prev = prev.prev_named_sibling
        body = n.child_by_field_name('body')
        signature = ' '.join(data[n.start_byte:body.start_byte if body else n.end_byte].decode().split())
        entries.append([module, n.start_point.row+1, name, test, signature, sorted(set(calls(body))) if body else []])
    for child in n.named_children:
        visit(child)
for path in sorted(root.rglob('*.rs')):
    module = path.relative_to(root).as_posix()
    data = path.read_bytes()
    tree = parser.parse(data)
    if tree.root_node.has_error:
        print('Check parse',module)
    visit(tree.root_node)
# Match names only. Rust method resolution needs type information.
names = {entry[2] for entry in entries}
for entry in entries:
    entry[5] = [name for name in entry[5] if name in names]
dest.mkdir(exist_ok=True,parents=True)
(dest/'systems.json').write_text(json.dumps(entries, ensure_ascii=False), encoding='utf8')
print(len(entries), 'declarations including', sum(t[3] for t in entries),'tests in',len(set(t[0] for t in entries)), 'files')
