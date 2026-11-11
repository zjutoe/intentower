#!/usr/bin/env python3
"""Fixed T40 measurement controller; fixtures are not approval records."""
import argparse
from collections import Counter
from datetime import datetime, timezone
import hashlib
import json
from pathlib import Path
import subprocess
import time


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def load(path):
    return json.loads(path.read_text())


def save(path, value):
    path.write_text(json.dumps(value, ensure_ascii=False, indent=2) + '\n')


def stamp():
    return {'utc': datetime.now(timezone.utc).isoformat(), 'monotonic_ns': time.monotonic_ns()}


def command(args, cwd, out):
    started = stamp()
    result = subprocess.run(args, cwd=cwd, text=True, capture_output=True)
    duration = (time.monotonic_ns() - started['monotonic_ns']) / 1e9
    out.with_suffix('.stdout').write_text(result.stdout)
    out.with_suffix('.stderr').write_text(result.stderr)
    record = {'command': args, 'cwd': str(cwd), 'started': started,
              'seconds': duration, 'exit_code': result.returncode,
              'stdout': result.stdout, 'stderr': result.stderr}
    save(out.with_suffix('.json'), record)
    return record


parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('root', type=Path)
parser.add_argument('action', choices=['start', 'check', 'finish', 'calibrate', 'audit'])
parser.add_argument('trial', choices=['A-O', 'B-I', 'B-O', 'A-I', 'CAL'])
args = parser.parse_args()
config = load(args.root / 'control/config.json')
trial = args.trial
directory = args.root / trial
workspace = directory / 'workspace'
state_path = directory / 'state.json'
case = config['trials'][trial]
source = workspace / 'models/gate/m1.eventb'
assert digest(Path(__file__).resolve()) == config['controller_sha256'], 'controller drift'
for name, expected in case['immutable_sha256'].items():
    assert digest(workspace / name) == expected, f'immutable fixture drift: {name}'
for name, expected in config['tool_sha256'].items():
    assert digest(Path(name)) == expected, f'tool drift: {name}'

if args.action == 'start':
    assert trial != 'CAL' and not state_path.exists(), 'trial already dispatched'
    assert digest(source) == case['starting_m1_sha256'], 'trial starting bytes differ from registered seed'
    save(state_path, {'trial': trial, 'arm': case['arm'], 'started': stamp(),
                      'checks': [], 'finished': None})
    print(f'DISPATCHED {trial}')
elif args.action == 'check':
    state = load(state_path)
    assert not state['finished'] and len(state['checks']) < 3
    if state['checks']:
        assert state['checks'][-1]['exit_code'] != 0, 'last check passed;finish without another check'
        assert digest(source) != state['checks'][-1]['source_sha256'], 'repair must change candidate'
    index = len(state['checks']) + 1
    output = directory / f'checks/attempt-{index}'
    output.mkdir(parents=True, exist_ok=False)
    candidate_bytes = source.read_bytes()
    candidate_sha256 = hashlib.sha256(candidate_bytes).hexdigest()
    (output / 'm1.eventb').write_bytes(candidate_bytes)
    begin = time.monotonic_ns()
    static = command(['timeout', '20s', config['rossi'], 'validate', '--deny-warnings',
                      'models/gate/m1.eventb'], workspace, output / 'static')
    record = {'attempt': index, 'source_sha256': candidate_sha256,
              'static': static, 'gate': None, 'exit_code': static['exit_code']}
    if static['exit_code'] == 0 and case['arm'] == 'intentower':
        gate = command(['timeout', '60s', config['intentower'], 'gate', '--model-id', 'MODEL-008',
                        '--timeout-secs', '5', '--out', str(output / 'report.json'), 'models/gate'],
                       workspace, output / 'gate')
        record['gate'] = gate
        record['exit_code'] = gate['exit_code']
        if (output / 'report.json').is_file():
            report = load(output / 'report.json')
            record['po_total'] = report['po_total']
            record['status_counts'] = dict(Counter(o['status'] for o in report['obligations']))
    record['check_seconds'] = (time.monotonic_ns() - begin) / 1e9
    assert digest(source) == record['source_sha256'], 'candidate changed during check'
    state['checks'].append(record)
    save(state_path, state)
    print(json.dumps({'trial': trial, 'attempt': index, 'exit_code': record['exit_code'],
                      'seconds': record['check_seconds'], 'static_stdout': static['stdout'],
                      'static_stderr': static['stderr'], 'gate': record['gate']}, ensure_ascii=False))
    raise SystemExit(0 if record['exit_code'] == 0 else 2)
elif args.action == 'finish':
    state = load(state_path)
    assert not state['finished'] and state['checks']
    assert (workspace / 'handoff.md').is_file(), 'handoff required'
    if case['arm'] == 'intentower':
        assert (workspace / 'SPEC.md').is_file(), 'derived task-local Spec required'
    assert digest(source) == state['checks'][-1]['source_sha256'], 'final bytes differ from last checked bytes'
    state['finished'] = stamp()
    state['final_source_sha256'] = digest(source)
    state['delivery_status'] = 'completed' if state['checks'][-1]['exit_code'] == 0 else 'failed'
    state['repair_rounds'] = len(state['checks']) - 1
    state['workflow_seconds'] = (state['finished']['monotonic_ns'] - state['started']['monotonic_ns']) / 1e9
    state['workflow_po_seconds'] = sum(c['gate']['seconds'] for c in state['checks'] if c['gate'])
    state['workflow_check_seconds'] = sum(c['check_seconds'] for c in state['checks'])
    state['handoff_sha256'] = digest(workspace / 'handoff.md')
    state['spec_sha256'] = digest(workspace / 'SPEC.md') if (workspace / 'SPEC.md').is_file() else None
    save(state_path, state)
    print(json.dumps({'trial': trial, 'status': state['delivery_status'], 'seconds': state['workflow_seconds'],
                      'repairs': state['repair_rounds'], 'final_source_sha256': state['final_source_sha256']}))
else:
    if args.action == 'calibrate':
        assert trial == 'CAL'
        output = directory / 'calibration'
    else:
        assert trial != 'CAL'
        for other in ['A-O', 'B-I', 'B-O', 'A-I']:
            assert load(args.root / other / 'state.json')['finished'], 'all four deliveries must freeze first'
        assert digest(source) == load(state_path)['final_source_sha256'], 'post-delivery candidate drift'
        output = directory / 'hidden-audit'
    output.mkdir(exist_ok=False)
    gate = command(['timeout', '60s', config['intentower'], 'gate', '--model-id', 'MODEL-008',
                    '--timeout-secs', '5', '--out', str(output / 'report.json'), 'models/gate'],
                   workspace, output / 'gate')
    record = {'kind': args.action, 'trial': trial, 'gate': gate,
              'premise_check': None, 'source_sha256': digest(source)}
    if (output / 'report.json').is_file():
        report = load(output / 'report.json')
        record['po_total'] = report['po_total']
        record['status_counts'] = dict(Counter(o['status'] for o in report['obligations']))
        po_inputs = [i for i in report['inputs'] if i['role'] == 'po_artifact']
        if gate['exit_code'] == 0:
            projects = {str(Path(i['path']).parent) for i in po_inputs}
            assert len(projects) == 1 and report['po_total'] > 0
            premise = command(['timeout', '60s', config['premise_helper'], projects.pop(), str(output / 'premises')],
                              workspace, output / 'premise-check')
            record['premise_check'] = premise
    save(output / 'result.json', record)
    print(json.dumps({'trial': trial, 'kind': args.action, 'gate_exit': gate['exit_code'],
                      'po_total': record.get('po_total'), 'status_counts': record.get('status_counts'),
                      'premise_exit': record['premise_check']['exit_code'] if record['premise_check'] else None}))
