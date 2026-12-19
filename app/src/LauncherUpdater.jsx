import React, {useEffect, useRef, useState} from 'react';
import {invoke} from '@tauri-apps/api/core';
import {check} from '@tauri-apps/plugin-updater';
import {LauncherUpdates} from './launcher-update.mjs';

export function LauncherUpdater({idle, visible}) {
  const [state, setState] = useState({status:'idle'});
  const [automatic, setAutomatic] = useState(() => localStorage.getItem('leonida.autoUpdate') !== 'false');
  const controller = useRef(null), idleRef = useRef(idle), attempted = useRef('');
  idleRef.current = idle;
  useEffect(() => {
    const c = new LauncherUpdates({info: () => invoke('launcher_info'), check, changed: setState});
    controller.current = c;
    c.scan();
    const timer = setInterval(() => { if (idleRef.current) c.scan(); }, 60*60*1000);
    return () => { clearInterval(timer); c.changed = () => {}; c.close(); };
  }, []);
  useEffect(() => {
    if (automatic && idle && state.status === 'available' && attempted.current !== state.latest) {
      attempted.current = state.latest;
      controller.current?.install();
    }
  }, [automatic, idle, state.status, state.latest]);
  if (!visible && !['available','installing','installed'].includes(state.status)) return null;
  const busy = ['checking','installing'].includes(state.status);
  return <section className="panel launcher-update" aria-label="Aktualizacje launchera">
    <div className="sectionhead"><div><small>APLIKACJA</small><h2>Leonida Mod Manager {state.version && <span className="version">{state.version}</span>}</h2></div><span className="pill">{state.status === 'current' ? 'Aktualny' : 'Aktualizacje launchera'}</span></div>
    <p role="status">{state.message || 'Sprawdzanie wersji…'}</p>
    {state.status==='installing' && <progress max={state.total||undefined} value={state.total?state.received:undefined}/>}
    <label className="checkline"><input type="checkbox" checked={automatic} onChange={e=>{setAutomatic(e.target.checked);localStorage.setItem('leonida.autoUpdate', String(e.target.checked));}}/> Instaluj aktualizacje automatycznie, gdy nie trwa instalacja modów</label>
    <div className="actions"><button disabled={busy} onClick={()=>controller.current?.scan()}>Sprawdź teraz</button>{controller.current?.update && state.status!=='installed' && <button className="primary" disabled={busy||!idle} onClick={()=>controller.current?.install()}>Aktualizuj launcher</button>}</div>
  </section>;
}
