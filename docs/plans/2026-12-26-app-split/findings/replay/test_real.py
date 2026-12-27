"""Tests of real.py, each on a made-up checkout in a temporary folder."""
import json
import os
import shutil
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
sys.dont_write_bytecode = True

import real  # noqa: E402
import split  # noqa: E402

APP = 'crates/app/src/app.rs'
PANELS = 'crates/app/src/app/panels.rs'
SIDE = 'crates/app/src/app/side_panels.rs'


class Replay(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.root = folder.name

    def write(self, path, text):
        full = os.path.join(self.root, path)
        os.makedirs(os.path.dirname(full), exist_ok=True)
        with open(full, 'w', encoding='utf-8') as out:
            out.write(text)

    def test_moved_name_counts_in_the_child(self):
        items = {APP: {'1': ['fn a() {'], '2': ['fn b() {']}}
        self.write(APP, 'fn a() {}\nfn b() {}\n')
        self.assertEqual(real.replay(self.root, items).pairs, 1)
        self.write(APP, 'fn b() {}\n')
        self.write(PANELS, 'impl AppView {\n    pub(crate) fn a() {}\n}\n')
        self.assertEqual(real.replay(self.root, items).pairs, 0)

    def test_unplaced_name_counts_in_the_old_file_and_is_listed(self):
        items = {APP: {'1': ['fn gone() {'], '2': ['fn b() {']}}
        self.write(APP, 'use other::gone;\nfn b() {}\n')
        result = real.replay(self.root, items)
        self.assertEqual(result.pairs, 1)
        self.assertEqual(result.unplaced, [(APP, 'gone')])

    def test_name_in_two_children_counts_in_both(self):
        items = {APP: {'1': ['fn a() {'], '2': ['fn a() {']}}
        self.write(PANELS, 'fn a() {}\n')
        self.write(SIDE, 'fn a() {}\n')
        result = real.replay(self.root, items)
        self.assertEqual(result.pairs, 1)
        self.assertEqual(result.doubled, [(APP, 'a', [PANELS, SIDE])])

    def test_bare_mod_line_is_not_a_definition(self):
        old = 'crates/app/src/settings_view.rs'
        child = 'crates/app/src/settings_view/save.rs'
        items = {old: {'1': ['fn save(&mut self) {']}}
        self.write(old, 'mod save;\npub(crate) mod save; // moved\n')
        self.write(child, 'fn save() {}\n')
        result = real.replay(self.root, items)
        self.assertEqual(result.homes[old], {'save': [child]})
        self.write(old, 'mod save {\n}\n')
        result = real.replay(self.root, items)
        self.assertEqual(result.homes[old], {'save': [old]})

    def test_missing_or_corrupt_items_exit_2(self):
        script = os.path.join(self.root, 'replay', 'real.py')
        os.makedirs(os.path.dirname(script))
        shutil.copy(real.__file__, script)
        for text in (None, '{'):
            if text is not None:
                self.write('shared-items.json', text)
            done = subprocess.run(
                [sys.executable, '-I', '-B', script, self.root],
                capture_output=True, text=True)
            self.assertEqual(done.returncode, 2, done.stderr)
            self.assertIn('shared-items.json', done.stderr)
            self.assertNotIn('Traceback', done.stderr)

    def real_items(self):
        path = os.path.join(HERE, '..', 'shared-items.json')
        with open(path, encoding='utf-8') as data:
            return json.load(data)

    def test_empty_checkout_gives_99(self):
        self.assertEqual(real.replay(self.root, self.real_items()).pairs, 99)

    def test_planned_table_gives_80(self):
        for groups in split.M.values():
            for group, names in groups.items():
                self.write('crates/app/src/%s.rs' % group,
                           ''.join('fn %s() {}\n' % n for n in names.split()))
        self.assertEqual(real.replay(self.root, self.real_items()).pairs, 80)


if __name__ == '__main__':
    unittest.main()
