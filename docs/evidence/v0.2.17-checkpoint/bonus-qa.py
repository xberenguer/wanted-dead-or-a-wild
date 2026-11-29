"""Native genuine bonus buys and infinite-auto continuation. No forced outcomes.
Cadence is from partial panel-transfer counters; not optical/minimum FPS.
"""
from pathlib import Path
import argparse,json,re,secrets,time
import sys
sys.path.insert(0,str(Path(__file__).resolve().parents[1]));import qa_menu_volume_v010 as shared
import sys
sys.path.insert(0,str(Path(__file__).resolve().parent));import install as control
u=control.u
import framing

def main():
    ap=argparse.ArgumentParser(description=__doc__);ap.add_argument('--execute',action='store_true');ap.add_argument('--output',default='v017-native-bonuses');args=ap.parse_args()
    installed=json.loads((u.GUARD/'runs/active-v017-20261129/result.json').read_text())
    u.require(installed['installed'] and installed['stage_verified'] and installed['active_proof_verified'],'verified v14 install required')
    receipt=installed['candidate'];u.require(receipt['version']=='0.2.17' and receipt['requested_features']==[],'normal v14 required')
    if not args.execute:print(json.dumps({'preflight_passed':True,'device_calls':0,'features':['Train','Duel','Collect']}));return
    import serial.tools.list_ports
    ports=[v.device for v in serial.tools.list_ports.comports() if (v.serial_number or '').lower()=='c4:9e:7e:0c:52:58'];u.require(len(ports)==1,'one matched Waveshare')
    out=u.BASE/'work'/args.output;u.require(out.parent==u.BASE/'work' and not out.exists(),'new native report directory required');out.mkdir()
    pins=json.loads((u.GUARD/'v027-baseline.json').read_text());b=shared.Recorded(ports[0],out,pins['esptool'],pins['python'],expected_device_identity_sha256=u.DEVICE,timeout=60)
    expected={'contract':u.p.CONTRACT,'offset':u.TARGET,'subtype':16,'elf_sha256':receipt['elf_sha256'],'table_sha256':u.p.TABLE_SHA,'xip_psram':False,'probe_error':None}
    report={'passed':False,'app_sha256':receipt['app_sha256'],'states':[],'cases':[],'scope':'Actual public UI purchases and generated outcomes; partial panel counters only. All three features must retain owner usable with zero faults. No original-odds/optical/minimum-FPS claim.'}
    def pump(seconds):
        end=time.monotonic()+seconds
        while time.monotonic()<end:b.log.extend(b.serial.read(16384))
    def query(keys=b''):
        u.require(set(keys)<=set(b'slhR'),'public physical-button equivalents only')
        start=len(b.log);b.serial.write(keys+b'?');b.serial.flush();end=time.monotonic()+6
        while time.monotonic()<end:
            pump(.025);data=b.log[start:]
            states=re.findall(rb'WANTED ms=[^\r\n]+pipeline=dual-core Rust',data)
            rng=re.findall(rb'WANTED RNG algorithm=AES256-CTR-DRBG entropy_captures=(\d+) fault=([^ ]+) diagnostics=(true|false)',data)
            owner=re.findall(rb'WANTED REELS usable=(true|false) faults=(\d+) last_error=([^\r\n]+)',data)
            if states and rng and owner:
                state=dict(re.findall(r'(\w+)=([^ ]+)',states[-1].decode()));state.update(entropy_captures=int(rng[-1][0]),rng_fault=rng[-1][1].decode(),owner_usable=owner[-1][0].decode(),owner_faults=int(owner[-1][1]),owner_error=owner[-1][2].decode())
                u.require(int(state['volume'])<=10 and state['rng_fault']=='None','quiet healthy RNG invariant')
                for key in ['underruns','vs_errors','fx_errors','fx_clock_errors','compact_frame_errors','bg_load_errors','store_errors','pref_accounting_errors']:u.require(state[key]=='0','native error '+key)
                u.require(state['owner_usable']=='true' and state['owner_faults']==0 and state['owner_error']=='None','retained reel ownership failed');u.require(b'PANIC' not in b.log,'native panic');report['states'].append(state);return state
        raise ValueError('fresh native status timeout')
    def boot():
        before=len(b.log)
        cap=b.boot_capability(secrets.token_hex(16));u.require(all(cap.get(k)==v for k,v in expected.items()),'wrong mapped app')
        nonce=secrets.token_bytes(16);proof=b.request_proof(framing.encode(nonce));u.require(proof.get('nonce')==nonce.hex() and all(proof.get(k)==v for k,v in expected.items()),'fresh proof differs')
        kat=re.findall(rb'WANTED RNG primitive_self_test=Ok\(\(\)\) elapsed_us=(\d+)',b.log[before:]);u.require(kat,'actual native primitive known-answer test required')
        report.setdefault('boots',[]).append({'proof':proof,'primitive_self_test_elapsed_us':int(kat[-1])})
        state=query();u.require(state['screen']=='Splash' and state['credits']=='0' and state['auto']=='0','fresh zero boot')
        u.require(0<int(state['bet'])<=200,'bounded feature costs require a stake at most $2')
        return state
    prior_volume=None
    def volume_menu():
        state=query()
        for _ in range(5):
            if state['screen']=='Menu':break
            state=query(b'h')
        u.require(state['screen']=='Menu','menu reachable while paused')
        state=query(b'l'*((11-int(state['selected']))%16)+b's')
        u.require(state['screen']=='Volume','volume reachable')
        return state
    try:
        first=boot();prior_volume=int(first['volume'])
        u.require(prior_volume==10,'preserve known user-requested10%; no unreviewed override')
        report['initial_audio']={k:first[k] for k in ['volume','sound','music']}
        state=volume_menu();state=query(b'l'*9)
        u.require(state['volume']=='1','quiet temporary QA level')
        query(b'h');pump(.7)
        for mode,menu,price in [('Train',2,80),('Duel',3,200),('Collect',4,400)]:
            initial=boot();u.require(initial['volume']=='1','quiet feature QA retained');stake=int(initial['bet']);state=query(b'ssssssslllllls');u.require(state['screen']=='Game' and state['credits']=='500000' and state['phase']=='Ready' and int(state['bet'])==stake,'five-tap actual funding without wager')
            state=query(b'h');u.require(state['screen']=='Menu','menu admission')
            moves=(menu-int(state['selected']))%16
            state=query(b'l'*moves+b's');u.require(state['screen']=='Confirm' and state['credits']=='500000','feature card without debit')
            state=query(b's');u.require(state['screen']=='Confirm' and state['credits']=='500000','arming is not a debit')
            before=state;state=query(b's');u.require(state['mode']==mode and state['phase']=='Intro' and int(state['credits'])==500000-stake*price,'exact single feature debit')
            u.require(state['entropy_captures']>before['entropy_captures'],'fresh entropy before feature debit')
            state=query(b'R');u.require(state['auto']=='65535','infinite auto enabled')
            case={'mode':mode,'stake_minor':stake,'purchase_minor':stake*price,'states_seen':[],'feature_to_base_paid_spin':False,'auto_never_stopped_in_feature':True,'cadence_scope':'Deltas between consecutive status samples within this feature; partial motion transfers only; transitions/full frames excluded'}
            motion_n=motion_us=vs_n=vs_us=0;last=state;end=time.monotonic()+300;seen=set();start_capture=state['entropy_captures']
            while time.monotonic()<end:
                pump(.035);state=query();identity=(state['mode'],state['phase'],state['remaining'])
                if identity not in seen:seen.add(identity);case['states_seen'].append(list(identity));print(json.dumps({'feature':mode,'mode':state['mode'],'phase':state['phase'],'remaining':state['remaining'],'entropy_captures':state['entropy_captures']}),flush=True)
                if state['mode']!='Base':u.require(state['auto']=='65535','infinite autoplay stopped inside feature')
                if last['mode']!='Base' and state['mode']==last['mode']:
                    motion_n+=int(state['panel_motion_count'])-int(last['panel_motion_count']);motion_us+=int(state['panel_motion_total_us'])-int(last['panel_motion_total_us'])
                    vs_n+=int(state['vs_panel_count'])-int(last['vs_panel_count']);vs_us+=int(state['vs_panel_total_us'])-int(last['vs_panel_total_us'])
                if state['mode']=='Base' and state['phase']=='Spin':
                    case['feature_to_base_paid_spin']=True;state=query(b'R');u.require(state['auto']=='0','manual infinite-auto stop');break
                last=state
            u.require(case['feature_to_base_paid_spin'],'automatic next paid Base spin not reached')
            case.update(entropy_captures_during_feature=state['entropy_captures']-start_capture,partial_motion={'intervals':motion_n,'total_us':motion_us,'fps':motion_n*1e6/motion_us if motion_us else None},vs_partial={'intervals':vs_n,'total_us':vs_us,'fps':vs_n*1e6/vs_us if vs_us else None},worst_partial_us=int(state['panel_motion_worst_us']),owner_usable_after_feature=state['owner_usable'],owner_faults=state['owner_faults'],owner_error=state['owner_error'],audio_underruns=int(state['underruns']))
            report['cases'].append(case);print(json.dumps(case),flush=True)
        report['passed']=True
    except BaseException as error:report['error']=repr(error);raise
    finally:
        # Restore the user's actual level using public UI controls, including
        # after a failed case. No host journal writes or persistent QA override.
        try:
            if prior_volume is not None:
                state=volume_menu()
                u.require(0<=int(state['volume'])<=10,'bounded restore level')
                state=query(b's'*(prior_volume-int(state['volume'])))
                u.require(int(state['volume'])==prior_volume,'restore requested level')
                query(b'h');pump(.7)
                report['final']=boot()
                u.require(report['final']['volume']==str(prior_volume),'restored level survives fresh zero boot')
                report['handback']=query(b's');u.require(report['handback']['screen']=='Game'and report['handback']['credits']=='0'and report['handback']['auto']=='0','fresh zero reels handback')
                for key in ['sound','music']:u.require(report['final'][key]==report['initial_audio'][key],'audio preference changed')
                report['qa_volume_restored']=True
        except BaseException as restore_error:
            report['passed']=False;report['restore_error']=repr(restore_error)
        b.close();(out/'serial.log').write_bytes(b.log);(out/'checks.json').write_text(json.dumps(report,indent=2)+'\n')
    u.require(report['passed'] and report.get('qa_volume_restored'),'native checks/restore failed')
    print(json.dumps({'passed':True,'cases':len(report['cases']),'final_volume':report['final']['volume']}),flush=True)
if __name__=='__main__':main()
