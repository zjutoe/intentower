from pathlib import Path
import sys,importlib.util,json,tempfile,shutil,hashlib,copy
sys.dont_write_bytecode=True
repo=Path('/home/mye/src/llm/intentower');src=repo/'evidence/experiments/C-02';root=Path(tempfile.mkdtemp(prefix='intentower-c02-r2-independent-'));sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
spec=importlib.util.spec_from_file_location('c02r2',src/'benchmark.py');m=importlib.util.module_from_spec(spec);spec.loader.exec_module(m)
original={k:getattr(m,k) for k in ['schedule','run_command','host','sha']};copytree=m.shutil.copytree
out={'workspace':str(root),'reviewed_sha256':{str(p.relative_to(repo)):sha(p) for p in [src/'benchmark.py',src/'protocol.json',src/'calibration.json',src/'review/benchmark-round1.py',src/'review/protocol-round1.json',src/'review/preparation-round1.json']},'probes':{}}

def setup(name,one=True):
 for k,v in original.items():setattr(m,k,v)
 m.shutil.copytree=copytree;r=root/name;r.mkdir();m.REPO=r;m.BASE=r/'evidence/experiments/C-02';m.BASE.mkdir(parents=True)
 shutil.copyfile(src/'protocol.json',m.BASE/'protocol.json')
 for rel in ['schemas/report.schema.json','project.json']:
  p=r/rel;p.parent.mkdir(parents=True,exist_ok=True);shutil.copyfile(src/'inputs'/rel,p)
 tool=r/'fake-tool';tool.write_text('never executed')
 state={'repository_hashes':{},'executable_sha256':{str(tool):sha(tool)},'executables':{'intentower':str(tool)},'prior_work_sha256':{},'snapshot_paths':[],'runtime_root':str(r/'runtime')}
 m.write(m.BASE/'input-state.json',state);m.write(m.BASE/'freeze.json',{'sha256':{str((m.BASE/'protocol.json').relative_to(r)):sha(m.BASE/'protocol.json')}})
 m.host=lambda:{'synthetic_host':True}
 if one:m.schedule=lambda p:original['schedule'](p)[:1]
 def fake(argv,folder,deadline,grace):
  for f in ['stdout.txt','stderr.txt']:(folder/f).write_text('synthetic log')
  po=folder/'probe.bpo';po.write_text('synthetic byte fixture')
  report={'schema_version':'1.0','model_id':'MODEL-004','inputs':[{'path':str(po),'sha256':sha(po),'role':'po_artifact'}],'tools':m.read(r/'project.json')['expected_tool_versions'],'build_ok':True,'po_total':6,'obligations':[{'id':f'probe::evt/inv{n}/INV','kind':'INV','status':'SMT_DISCHARGED','elapsed_ms':n+1} for n in range(6)],'issues':[],'gate':{'status':'PASS','reasons':[]},'scope':{'eventb_model_smt_checked':True,'implementation_formally_verified':False}}
  m.write(folder/'report.json',report)
  return {'command':argv,'wall_seconds':.25,'wall_ns':250000000,'exit_code':0,'outer_timeout':False,'launch_error':None,'cleanup_error':None,'stdout_sha256':sha(folder/'stdout.txt'),'stderr_sha256':sha(folder/'stderr.txt')}
 m.run_command=fake
 return r,tool,fake

def invoke():
 exc=None
 try:m.run()
 except BaseException as e:exc=type(e).__name__+':'+str(e)
 return {'exception':exc,'campaign':m.read(m.BASE/'campaign.json'),'summary':m.read(m.BASE/'summary.json')}

r,tool,fake=setup('F1_deleted_tool')
def disappear(*args):
 v=fake(*args);tool.unlink();return v
m.run_command=disappear;x=invoke();assert x['exception'] is None and not x['campaign']['fixed_input_environment_intact'] and x['campaign']['executable_drift_at_end'];out['probes']['F1_deleted_tool']=x
r,tool,fake=setup('F1_host_unavailable');m.host=lambda:(_ for _ in ()).throw(OSError('synthetic host unavailable'));x=invoke();assert x['exception'] is None and x['campaign']['host_at_end']['observation_error'];out['probes']['F1_host_unavailable']=x
r,tool,fake=setup('F2_final_protocol_change');before=m.read(m.BASE/'protocol.json')
def mutate(*args):
 v=fake(*args);m.write(m.BASE/'protocol.json',{'cases':[],'limits_of_conclusion':['MUTATED']});return v
m.run_command=mutate;x=invoke();assert x['exception'] is None and not x['campaign']['fixed_input_environment_intact'] and x['campaign']['freeze_drift_at_end'];assert x['campaign']['protocol_used']==before and x['summary']['scope']==before['limits_of_conclusion'] and len(x['summary']['groups'])==10;out['probes']['F2_final_protocol_change']=x
r,tool,fake=setup('F2_manifest_deleted')
def manifest_deleted(*args):
 v=fake(*args);(m.BASE/'freeze.json').unlink();return v
m.run_command=manifest_deleted;x=invoke();assert not x['campaign']['fixed_input_environment_intact'] and x['campaign']['freeze_drift_at_end'];out['probes']['F2_manifest_deleted']=x
r,tool,fake=setup('F3_archive_failure',one=False);m.shutil.copytree=lambda *a,**kw:(_ for _ in ()).throw(OSError('synthetic archive failure'));x=invoke();g=x['summary']['groups'][0];assert x['exception']=='SystemExit:2' and len(x['campaign']['not_attempted'])==104;assert g['attempted']==g['valid_reports']==g['expected_outcomes']==g['pass_count']==1 and g['observed_wall_seconds']=={'n':1,'value':.25};assert g['po_status_counts']=={'SMT_DISCHARGED':6} and g['archive_status_counts']=={'failed':1} and len(g['po_sample_runs_missing'])==1;assert Path(x['campaign']['attempts'][0]['runtime_path'],'report.json').is_file();out['probes']['F3_archive_failure']=x
# Summary denominator stress: good archive, validated-but-unarchived, invalid report, missing timing.
r,tool,fake=setup('mixed_summary');x=invoke();campaign=x['campaign'];first=copy.deepcopy(campaign['attempts'][0]);rows=[]
for i,wall in enumerate([1,3,2,None],1):
 row=copy.deepcopy(first);row.update(slot=i+5,phase='repeated',repetition=i,wall_seconds=wall)
 if i==2:row.update(archive_status='failed',archive_error='synthetic archive failure')
 if i==3:row.update(report={'valid':False,'gate':'INCOMPLETE','counts':{},'errors':['synthetic_report_error']},expected_outcome=False,exit_code=2)
 if i==4:row.pop('report');row.update(invocation_state='starting',expected_outcome=False,exit_code=None,launch_error='invocation_not_returned',archive_status='pending')
 rows.append(row)
campaign['attempts']=rows;campaign['not_attempted']=[{'slot':i,'reason':'synthetic remainder'} for i in range(101)];m.write(m.BASE/'campaign.json',campaign);m.summarize();summary=m.read(m.BASE/'summary.json');g=next(g for g in summary['groups'] if g['case']=='small_pass' and g['phase']=='repeated')
assert summary['attempted']==4 and summary['not_attempted']==101
assert g['attempted']==4 and g['valid_reports']==2 and g['expected_outcomes']==2 and g['pass_count']==2 and g['missing_wall_observations']==1
assert g['observed_wall_seconds']['n']==3 and g['observed_wall_seconds']['p50']==2 and g['observed_wall_seconds']['p95']==3
assert g['conditional_valid_report_wall_seconds']['n']==2 and g['conditional_valid_report_wall_seconds']['p50']==1
assert g['po_status_counts']=={'SMT_DISCHARGED':12} and g['per_po_elapsed_ms_by_status']['SMT_DISCHARGED']['n']==6 and len(g['po_sample_runs_missing'])==1
out['probes']['mixed_summary']=g
cal=m.read(src/'calibration.json');out['calibration_binding']={'controller':cal['controller_sha256']==sha(src/'benchmark.py'),'protocol':cal['protocol_sha256']==sha(src/'protocol.json')};assert all(out['calibration_binding'].values())
out['reviewed_files_unchanged']=all(sha(repo/p)==h for p,h in out['reviewed_sha256'].items());assert out['reviewed_files_unchanged']
(root/'results.json').write_text(json.dumps(out,ensure_ascii=False,indent=2)+'\n');Path('/tmp/intentower-c02-r2-review-workspace.txt').write_text(str(root)+'\n')
print(json.dumps({'workspace':str(root),'probes':list(out['probes']),'all_assertions_passed':True,'calibration_binding':out['calibration_binding'],'inputs_unchanged':out['reviewed_files_unchanged']},ensure_ascii=False))
