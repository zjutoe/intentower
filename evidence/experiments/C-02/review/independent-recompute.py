from pathlib import Path
from collections import Counter,defaultdict
from decimal import Decimal
import argparse
import json,math,hashlib,datetime,re,xml.etree.ElementTree as ET
import jsonschema
b = Path(__file__).resolve().parents[1]
repo = b.parents[2]
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest();read=lambda p:json.loads(p.read_text())
protocol=read(b/'protocol.json');c=read(b/'campaign.json');s=read(b/'summary.json');f=read(b/'freeze.json');state=read(b/'input-state.json');manifest=read(b/'data-manifest.json');review=read(b/'review/preparation-round2.json');md=(b/'result.md').read_text()
core=['protocol.json','freeze.json','input-state.json','campaign.json','summary.json','data-manifest.json','result.md','review/preparation-round2.json'];hashes={str((b/p).relative_to(repo)):sha(b/p) for p in core}
assert len(manifest['sha256'])==1472
for path,h in manifest['sha256'].items():assert sha(repo/path)==h,path
actual_data={str(p.relative_to(repo)) for p in (b/'runs').rglob('*') if p.is_file()}|{str((b/'campaign.json').relative_to(repo)),str((b/'summary.json').relative_to(repo))}
assert set(manifest['sha256'])==actual_data
allowed_frozen={str((b/x).relative_to(repo)) for x in core}|{str(p.relative_to(repo)) for p in (b/'inputs').rglob('*') if p.is_file()}
verified_freeze={p:sha(repo/p)==h for p,h in f['sha256'].items() if p in allowed_frozen};assert all(verified_freeze.values())
assert c['freeze_sha256']==manifest['protocol_freeze_sha256']==sha(b/'freeze.json')
assert c['protocol_used']==protocol and c['protocol_used_sha256']==sha(b/'protocol.json') and s['campaign_sha256']==sha(b/'campaign.json')
assert f['sha256']['evidence/experiments/C-02/benchmark.py']==review['reviewed_sha256']['evidence/experiments/C-02/benchmark.py']
assert f['sha256']['evidence/experiments/C-02/protocol.json']==review['reviewed_sha256']['evidence/experiments/C-02/protocol.json']
for rel in state['snapshot_paths']:assert sha(b/'inputs'/rel)==state['repository_hashes'][rel],rel
for k in ['repository_drift_at_end','executable_drift_at_end','freeze_drift_at_end','prior_workspace_drift_at_end']:assert c[k]==[],k
assert c['fixed_input_environment_intact'] and s['fixed_input_environment_intact'] and c['stop_reason'] is None and not c['not_attempted']
assert manifest['attempts']==105 and manifest['not_attempted']==0
expected=[]
for i,case in enumerate(protocol['cases']):expected.append(dict(slot=i+1,phase='first_observed',repetition=0,case=case['id']))
for n in range(20):
 order=protocol['cases'][n%5:]+protocol['cases'][:n%5]
 for case in order:expected.append(dict(slot=len(expected)+1,phase='repeated',repetition=n+1,case=case['id']))
assert expected==c['schedule'] and len(c['attempts'])==105
assert [{k:a[k] for k in ['slot','phase','repetition','case']} for a in c['attempts']]==expected
assert len({a['runtime_path'] for a in c['attempts']})==len({a['archive'] for a in c['attempts']})==105
schema=jsonschema.Draft202012Validator(read(b/'inputs/schemas/report.schema.json'));versions=read(b/'inputs/project.json')['expected_tool_versions'];cases={v['id']:v for v in protocol['cases']};rows=[];refs={};input_count=0;po_count=0;unsupported=[]
# Historical absolute paths identify recorded commands. Only read files under this checkout.
recorded_root = Path(c['attempts'][0]['cwd'])
assert recorded_root.is_absolute() and recorded_root / 'target/debug/intentower' == Path(state['executables']['intentower'])
for ix,a in enumerate(c['attempts']):
 case=cases[a['case']];folder=repo/a['archive'];runtime=Path(a['runtime_path']);r=read(folder/'report.json');schema.validate(r)
 assert a['wall_seconds']==a['wall_ns']/1e9 and a['wall_ns']>0
 assert a['command']==[state['executables']['intentower'],'gate',str(recorded_root/case['directory']),'--model-id',case['model_id'],'--policy',str(recorded_root/'project.json'),'--timeout-secs','10','--out',str(runtime/'report.json')]
 assert a['cwd']==str(recorded_root) and a['invocation_state']=='returned' and a['archive_status']=='complete'
 assert not a['outer_timeout'] and not a['right_censored'] and a['launch_error'] is None and a['cleanup_error'] is None
 assert sha(folder/'stdout.txt')==a['stdout_sha256'] and sha(folder/'stderr.txt')==a['stderr_sha256'] and sha(folder/'report.json')==a['report']['report_sha256']
 assert r['tools']==versions and r['model_id']==case['model_id'] and r['build_ok']
 assert r['po_total']==len(r['obligations'])==len({o['id'] for o in r['obligations']})>0
 counts=dict(Counter(o['status'] for o in r['obligations']));assert counts==case['counts']==a['report']['counts']
 assert a['exit_code']==case['exit_code']=={'PASS':0,'FAIL':1,'INCOMPLETE':2}[r['gate']['status']] and r['gate']['status']==case['gate']==a['report']['gate']
 assert r['scope']=={'eventb_model_smt_checked':True,'implementation_formally_verified':False}
 signature=sorted((o['id'],o['kind'],o['status']) for o in r['obligations']);digest=hashlib.sha256(json.dumps(signature).encode()).hexdigest();assert digest==a['report']['po_signature_sha256'];assert refs.setdefault(a['case'],signature)==signature
 assert a['expected_outcome'] and a['po_signature_matches_reference'] and a['report']['valid'] and not a['report']['errors']
 mapped=[];xmlids=[]
 for item in r['inputs']:
  original=Path(item['path'])
  if original.is_relative_to(runtime):arch=folder/original.relative_to(runtime)
  else:
   rel=original.relative_to(recorded_root);assert str(rel) in state['snapshot_paths'];arch=b/'inputs'/rel
  assert sha(arch)==item['sha256'];input_count+=1
  mapped.append({'original':str(original),'archived':str(arch.relative_to(repo)),'sha256':item['sha256'],'role':item['role']})
  if item['role']=='po_artifact':
   tree=ET.parse(arch).getroot();xmlids.extend(arch.stem+'::'+e.attrib['name'] for e in tree if e.tag=='org.eventb.core.poSequent')
 assert mapped==a['report']['inputs'];assert set(xmlids)=={o['id'] for o in r['obligations']} and len(xmlids)==len(set(xmlids))==r['po_total']
 assert (folder/'stdout.txt').read_text().splitlines()[0]==f"{case['gate']} {r['po_total']} obligations, inputs {len(r['inputs'])}"
 assert (folder/'stderr.txt').read_bytes()==b''
 for po in r['obligations']:
  if po['status']=='UNSUPPORTED':unsupported.append({'id':po['id'],'elapsed_ms':po['elapsed_ms'],'detail':po.get('detail')});assert po['elapsed_ms']==0
 po_count+=r['po_total'];rows.append((a,r))
 if ix+1<len(c['attempts']):
  t=datetime.datetime.fromisoformat(a['started_at_utc']);nt=datetime.datetime.fromisoformat(c['attempts'][ix+1]['started_at_utc']);assert (nt-t).total_seconds()>=a['wall_seconds']-.002

def quant(v):
 v=sorted(v);n=len(v);return {'n':n,'p50':v[(n-1)//2] if n else None,'p95':v[(95*n+99)//100-1] if n else None,'min':v[0] if n else None,'max':v[-1] if n else None}
groups=[];tables=[]
for case in protocol['cases']:
 for phase in ['first_observed','repeated']:
  group=[(a,r) for a,r in rows if a['case']==case['id'] and a['phase']==phase];walls=[a['wall_ns']/1e9 for a,r in group];samples=defaultdict(list);counts=Counter()
  for a,r in group:
   for po in r['obligations']:counts[po['status']]+=1;samples[po['status']].append(po['elapsed_ms'])
  recomputed={'case':case['id'],'model_id':case['model_id'],'phase':phase,'planned':1 if phase=='first_observed' else 20,'attempted':len(group),'valid_reports':len(group),'expected_outcomes':len(group),'pass_count':sum(r['gate']['status']=='PASS' for a,r in group),'gate_counts':dict(Counter(r['gate']['status'] for a,r in group)),'exit_counts':dict(Counter(str(a['exit_code']) for a,r in group)),'outer_timeouts':0,'missing_wall_observations':0,'launch_errors':0,'archive_status_counts':{'complete':len(group)},'po_sample_runs_missing':[],'report_error_counts':{},'observed_wall_seconds':quant(walls) if phase=='repeated' else {'n':1,'value':walls[0]},'conditional_valid_report_wall_seconds':quant(walls) if phase=='repeated' else None,'exceeds_10s':sum(v>10 for v in walls),'exceeds_15s':sum(v>15 for v in walls),'po_status_counts':dict(counts),'per_po_elapsed_ms_by_status':{k:quant(v) for k,v in samples.items()} if phase=='repeated' else None}
  assert recomputed==next(x for x in s['groups'] if x['case']==case['id'] and x['phase']==phase),(case['id'],phase)
  groups.append(recomputed)
 first=next(x for x in groups if x['case']==case['id'] and x['phase']=='first_observed')['observed_wall_seconds']['value'];g=groups[-1];vals=[first,g['observed_wall_seconds']['p50'],g['observed_wall_seconds']['p95']];line=next(l for l in md.splitlines() if l.startswith('| '+case['model_id']+' ') and ' / ' in l);cells=[v.strip() for v in line.strip('|').split('|')];assert cells[1]==f"{sum(case['counts'].values())} / {case['gate']}" and cells[2:5]==[f'{v:.3f}' for v in vals] and cells[5]=='20/20'
 tables.append({'case':case['id'],'model_id':case['model_id'],'first':first,'p50':vals[1],'p95':vals[2]})
 for status,q in g['per_po_elapsed_ms_by_status'].items():
  line=f"| {case['model_id']} | {status} | {q['n']} | {q['p50']} | {q['p95']} |";assert line in md,line
assert s['attempted']==105 and s['not_attempted']==0
assert c['elapsed_seconds']<900 and f"{c['elapsed_seconds']:.2f}" in md
out={'reviewed_core_sha256':hashes,'manifest_entries_verified':len(manifest['sha256']),'manifest_exact_data_file_set':True,'frozen_in_scope_checks':verified_freeze,'frozen_out_of_scope_not_reread':[p for p in f['sha256'] if p not in allowed_frozen],'snapshots_verified':len(state['snapshot_paths']),'attempt_count':len(rows),'schedule_exact':True,'xml_po_ids_and_report_total_checks':105,'report_input_hash_checks':input_count,'total_po_observations':po_count,'exit_counts':dict(Counter(str(a['exit_code']) for a,r in rows)),'gate_counts':dict(Counter(r['gate']['status'] for a,r in rows)),'expected_outcomes':len(rows),'groups':groups,'markdown_latency_table':tables,'unsupported_unique_details':[dict(t) for t in {tuple(v.items()) for v in unsupported}],'campaign_elapsed_seconds':c['elapsed_seconds'],'sum_cli_wall_seconds':sum(a['wall_ns'] for a,r in rows)/1e9,'all_recomputed_summary_fields_equal':True,'terminal_audit_recorded_no_drift':True,'reviewed_inputs_unchanged':all(sha(repo/p)==h for p,h in hashes.items()),'data_manifest_sha256':sha(b/'data-manifest.json')}
parser = argparse.ArgumentParser(description="Verify the C-02 archive in this checkout.")
parser.add_argument("--out", type=Path, help="save the full recomputation to a new file")
args = parser.parse_args()
if args.out:
 with args.out.open("x", encoding="utf-8") as output:
  output.write(json.dumps(out,ensure_ascii=False,indent=2)+'\n')
print(json.dumps({k:v for k,v in out.items() if k in ['attempt_count','manifest_entries_verified','report_input_hash_checks','total_po_observations','exit_counts','gate_counts','expected_outcomes','markdown_latency_table','unsupported_unique_details','campaign_elapsed_seconds','sum_cli_wall_seconds','all_recomputed_summary_fields_equal']},ensure_ascii=False,indent=2))
