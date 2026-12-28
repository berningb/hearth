"""Run with python game/tools/test_workshop_check.py. Never edit real game files."""
from unittest import TestCase, main
from unittest.mock import patch
import workshop_check as w

class WorkshopGate(TestCase):
    def test_installed_library(self):
        self.assertEqual(w.validate(), [])

    def test_regressions(self):
        read = w.read
        def modified(path):
            data = read(path)
            if path.name == "coverage.json":
                data['visible'].append(data['visible'][0])
                data['controls']['Lantern'].pop('Wind direction')
                data['hashes']['view.js'] = 'stale'
            elif path.name == 'states.json':
                data['Lantern']=[row for row in data['Lantern'] if row[0]!='Unlit']
                data['Hare']=[]
            elif path.name == 'scenes.json':
                data['byKey'].pop('Lamp')
            elif path == w.REGISTRY:
                data['assets'].pop('Chest')
            return data
        with patch.object(w,'read',modified):
            errors = w.validate()
        for phrase in ['Repeated visible key','selectors Lantern','Stale browser QA for view.js',
                       'playback mismatch Lantern','No tested states Hare',
                       'Missing 3D assembly Lamp','Unreviewed asset Chest']:
            self.assertTrue(any(phrase in issue for issue in errors),phrase)

if __name__=='__main__':
    main()
