"""No real pilot observations. Construct controls in memory to test decision gates."""
import json, unittest
from pathlib import Path
from tools.pilot import score

class Pilot(unittest.TestCase):
    def setUp(self):
        self.study={k:True for k in json.loads(Path('validation/study-template.json').read_bytes())}
        self.study.update(owner='synthetic',weeks=4,safetyIncident=False,repeatStudy=False)
        self.results={os:dict(detected=8,falseBlocks=0) for os in ('Linux','Windows')}
        self.rows=[dict(caseId='test'+str(i),team='AB'[i%2],reviewer='R'+str(i%3),
            phase='baseline' if i<5 else 'pilot',repos='4',criteria='2',complexity='m',
            activeMinutes=12 if i<5 else 9,prepMinutes='2',setupMinutes='30',missed='no',
            unsafeReady='no',disclosure='no',eligible='yes' if i>=7 else 'no',voluntaryLeadReuse='yes' if i>=7 else 'no',
            agentAssisted='yes',confounder='none') for i in range(15)]
    def result(self):return score(self.rows,self.study,self.results)['decision']
    def test_gate_boundaries(self):
        self.assertEqual(self.result(),'advance')
        for r in self.rows:r['setupMinutes']=31
        self.assertEqual(self.result(),'revise')
        for r in self.rows:r['voluntaryLeadReuse']='no'
        self.assertEqual(self.result(),'stop-or-narrow')
    def test_missing_and_safety(self):
        self.rows.pop()
        self.assertEqual(self.result(),'hold')
        self.rows[0]['unsafeReady']='yes'
        self.assertEqual(self.result(),'pause')
        self.rows[0].update(unsafeReady='no',disclosure='yes')
        self.assertEqual(self.result(),'pause')
    def test_no_false_advance(self):
        self.study['windowsQualified']=False
        self.assertEqual(self.result(),'hold')
        self.study['windowsQualified']=True
        self.rows[-1]['missed']='yes'
        self.assertEqual(self.result(),'revise')
        self.rows[-1]['caseId']=self.rows[0]['caseId']
        with self.assertRaises(ValueError):self.result()
