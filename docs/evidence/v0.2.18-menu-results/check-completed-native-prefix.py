"""Verify only the completed Menu/Train prefix; retain failed overall-suite status."""
from pathlib import Path
import hashlib,json
D=Path(__file__).resolve().parent
attempt=json.loads((D/'interrupted-native-attempt/checks.json').read_text())
assert attempt['passed'] is False and attempt['error']=='AssertionError()'
assert attempt['version']=='0.2.18' and attempt['app_sha256']=='3befa08da6faf8c4ddfa0186bba5959b1abf78beb17149e0869bcee7af7d4b8f'
frames=attempt['frames'];states=attempt['states']
for name,fact in frames.items():
 raw=(D/'interrupted-native-attempt'/(name+'.rgb565')).read_bytes();assert len(raw)==434312 and hashlib.sha256(raw).hexdigest()==fact['sha256']
assert frames['main-menu-first']['sha256']==frames['main-menu-reopened']['sha256']
assert any((s['screen'],s['selected'])==('MainMenu','0')for s in states)
assert any((s['screen'],s['selected'])==('MainMenu','3')for s in states)
assert any((s['screen'],s['selected'])==('Menu','11')for s in states)
assert any(s['screen']=='Volume' for s in states)
assert len(attempt['cases'])==1
case=attempt['cases'][0]
assert case['mode']=='Train'and case['observed_free_spin_starts']==10 and case['complete_round_total_minor']==5080
assert case['all_217156_result_pixels_match_host']and case['infinite_auto_resumes_next_paid_base_spin']
assert (D/'interrupted-native-attempt/result-train.rgb565').read_bytes()==(D/'interrupted-native-attempt/expected-train.rgb565').read_bytes()
assert any((s['mode'],s['phase'],s['auto'])==('Base','Spin','65535') for s in states)
final=attempt['final'];assert (final['screen'],final['credits'],final['auto'])==('Game','0','0')
assert attempt['audio_preferences_restored']and all(final[k]==v for k,v in attempt['initial_audio'].items())
report={'passed':True,'scope':'Completed startup, public-button Menu/Settings navigation and genuine Train result/paid-Base continuation prefix ONLY; not full three-mode native acceptance','version':attempt['version'],'app_sha256':attempt['app_sha256'],'full_native_suite_passed':False,'full_native_suite_evidence':'interrupted-native-attempt/checks.json','unresolved_failure':'During following Duel Ready-to-Spin transition autoplay changed from65535 to0; cause unestablished. USB disappeared before retry.','pending':['Duel at Dawn result/continuation clean native check','Dead Man\u2019s Hand result/continuation native check','Optical/physical-audio acceptance'],'frames':list(frames),'completed_cases':attempt['cases'],'final':{k:final[k]for k in ['screen','credits','auto','volume','sound','music']},'audio_preferences_restored':True}
(D/'completed-prefix-checks.json').write_text(json.dumps(report,indent=2)+'\n')
print(json.dumps({k:report[k]for k in ['passed','scope','full_native_suite_passed']}))
