import json, tempfile, unittest, subprocess
from pathlib import Path
from demo import Session,git
from fixture.setup import write
def read(p):return json.loads(p.read_bytes())
class IncrementB(unittest.TestCase):
    def setUp(self):
        tmp=tempfile.TemporaryDirectory(prefix='B smoke ')
        self.addCleanup(tmp.cleanup)
        self.s=Session(Path(tmp.name)/'lab',True)
        self.plan=self.s.cwd/'plans/HW-042.json'
        self.ws=self.s.cwd/'workspace.json'
        self.path=self.s.root/'return.json'
    def reject(self,code,*args):
        r=subprocess.run(self.s.cmd(*args),cwd=self.s.cwd,capture_output=True,timeout=30)
        self.assertEqual(r.returncode,3,r.stderr)
        e=json.loads(r.stderr)
        self.assertEqual(e['code'],code,e)
        self.assertTrue(e['nextAction'])
    def test_order_identity_duplicates_and_reissue(self):
        s=self.s
        s.call('plan','--confirm')
        self.assertEqual(s.plan()['layers'],[['T1'],['T2','T3','T4']])
        self.reject('PREREQUISITE','packet','--repo','transfers-api')
        a=s.packet('shared-contracts')
        v=s.returned(a)
        for key,val,err in [('changeId','HW-123','OBSOLETE_PACKET'),('workspaceId','other','OBSOLETE_PACKET'),('planRevision',7,'OBSOLETE_PACKET'),('packetId','P-0','OBSOLETE_PACKET'),('candidate','0'*40,'CANDIDATE'),('time','badZ','INVALID_TIME'),('repo','transfers-api','TASK_REQUIRED')]:
            write(self.path,{**v,key:val})
            self.reject(err,'record','--from',str(self.path))
        write(self.path,v)
        for expected in [False,True]:
            result=json.loads(s.call('record','--from',str(self.path)))
            self.assertEqual(result['duplicate'],expected)
        write(self.path,{**v,'notes':'different'})
        self.reject('RETURN_CONFLICT','record','--from',str(self.path))
        b=s.packet('transfers-api')
        self.assertEqual(b['upstream'][0]['commit'],v['candidate'])
        write(self.path,{**s.returned(b),'upstream':[]})
        self.reject('OBSOLETE_PACKET','record','--from',str(self.path))
        s.packet('shared-contracts')
        self.assertEqual(s.plan()['progress']['T2']['state'],'blocked')
        s.call('record','--repo','shared-contracts','--head','HEAD')
        write(self.path,s.returned(b))
        self.reject('OBSOLETE_PACKET','record','--from',str(self.path))
    def test_question_and_filtered_decision(self):
        s=self.s
        s.fix()
        s.call('plan','--confirm')
        s.verify(rc=2)
        s.complete()
        s.status(0)
        s.packet('audit-events')
        args=['record','--repo','audit-events','--head','HEAD']
        s.call(*args,'--dry-run')
        self.assertEqual(s.plan()['progress']['T4']['state'],'issued')
        s.call(*args,'--question','Are retries safe?')
        m=json.loads(s.call('status','--repo','accounting-web','--json',rc=2))
        self.assertIn('question',str(m['blockers']))
        self.assertTrue(all('accounting-web' in r['inputs'] for r in m['results']))
        s.packet('audit-events')
        self.reject('RESOLUTION_REQUIRED',*args)
        s.call(*args,'--notes','Events owner confirmed the retry rule in AC-02.')
        s.status(0)
    def test_human_isolated_from_runner(self):
        s=self.s
        p=read(self.plan)
        p['links'][-1]['required']=True
        write(self.plan,p)
        s.call('plan','--confirm')
        s.complete()
        s.manual()
        self.assertEqual(sum(r['status']=='missing' for r in s.status(2)['results']),6)
        s.verify(rc=1)
        self.assertIn('Self-reported',s.call('report'))
        obs=s.root/'observation.json'
        v=read(obs)
        write(obs,{**v,'check':'deny-self'})
        self.reject('HUMAN_ONLY','record','--observation',str(obs))
        v['inputs'][0]['candidate']='0'*40
        write(obs,v)
        self.reject('OBSERVATION_INPUT','record','--observation',str(obs))
        s.fix()
        s.complete()
        s.manual('failed')
        s.verify('--retry',rc=1)
        m=json.loads(s.call('report','--json','--repo','transfers-api'))
        self.assertNotIn('ux-review',[r['check'] for r in m['results']])
        self.assertIn('ux-review',str(m['blockers']))
        self.assertEqual(m['decision'],'blocked')
        self.assertIn('AC-01 · blocked',s.call('report','--repo','transfers-api'))
        web=s.root/'accounting-web'
        git(web,'commit','-q','--allow-empty','-m','web change')
        self.assertEqual(next(r for r in s.status(2)['results'] if r['check']=='ux-review')['status'],'stale')
    def test_collector_timeout(self):
        s=self.s
        s.fix()
        s.call('plan','--confirm')
        s.complete()
        ws=read(self.ws)
        next(x for x in ws['checks'] if x['id']=='allow-other')['args'].append('--timeout')
        write(self.ws,ws)
        s.verify('--check','allow-other',rc=4)
        row=next(x for x in s.status(2)['results'] if x['check']=='allow-other')
        self.assertEqual(row['status'],'inconclusive')
        self.assertIn('COLLECTOR_TIMEOUT',row['observed'])
    def test_scope_modes(self):
        s=self.s
        p=read(self.plan)
        p['scope'][-1]['mode']='verify-only'
        p['tasks'].pop()
        write(self.plan,p)
        s.call('plan','--confirm')
        self.reject('TASK_REQUIRED','packet','--repo','audit-events')
        self.assertIn('Do not modify audit-events.',s.packet('shared-contracts')['exclusions'])
        git(s.root/'audit-events','commit','--allow-empty','-qm','changed')
        self.reject('VERIFY_ONLY','plan','--confirm')
        self.assertIn('verify-only',str(s.status(2)['blockers']))
        p['scope'][-1]['mode']='excluded'
        write(self.plan,p)
        self.reject('INVALID_INPUT','plan')
    def test_privacy_and_supersession(self):
        s=self.s
        p=read(self.plan)
        p['tasks'][0]['work']='Read /private/secret'
        write(self.plan,p)
        s.call('plan','--confirm')
        self.reject('PACKET_PRIVACY','packet','--repo','shared-contracts')
        p['revision']=2
        p['tasks'][0]['work']='Check actor IDs'
        write(self.plan,p)
        s.call('plan','--confirm')
        self.assertIn('Advisory boundary',s.call('packet','--repo','shared-contracts'))
        pkt=s.packet('shared-contracts')
        v=s.returned(pkt)
        v['notes']='<script>alert(1)</script> ghp_dummy'
        write(self.path,v)
        s.call('record','--from',str(self.path))
        self.assertNotIn('ghp_dummy',s.call('report'))
        p['revision']=3
        p['scope'][1]['reason']='Correction'
        write(self.plan,p)
        s.status(3)
        s.call('plan','--confirm')
        self.reject('OBSOLETE_PACKET','record','--from',str(self.path))
    def test_non_descendant(self):
        s=self.s
        s.fix()
        s.call('plan','--confirm')
        s.complete()
        s.packet('transfers-api')
        git(s.api,'checkout','-q','--detach','red')
        self.reject('GIT_INPUT','record','--repo','transfers-api','--head','HEAD')
    def test_change_of_evidence_authority(self):
        s=self.s
        s.call('plan','--confirm')
        ws=read(self.ws)
        i=next(i for i,c in enumerate(ws['checks']) if c['id']=='deny-self')
        ws['checks'][i]=dict(id='deny-self',kind='human',inputs=ws['repositories'],prompt='Did you see the request?')
        write(self.ws,ws)
        self.assertEqual(s.status(3)['decision'],'plan-required')
    def test_failed_export_keeps_current_packet(self):
        s=self.s
        s.call('plan','--confirm')
        pkt=s.packet('shared-contracts')
        s.call('packet','--repo','shared-contracts','--out','missing/path.json',rc=4)
        self.assertEqual(s.plan()['progress']['T1']['packetId'],pkt['packetId'])
