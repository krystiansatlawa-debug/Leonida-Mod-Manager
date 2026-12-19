import React,{useEffect,useRef,useState} from 'react';
import {invoke} from '@tauri-apps/api/core';
import * as THREE from 'three';
import {GLTFLoader} from 'three/addons/loaders/GLTFLoader.js';
import {OrbitControls} from 'three/addons/controls/OrbitControls.js';
function validateGlb(buffer){
 const v=new DataView(buffer);
 if(v.byteLength<20||v.getUint32(0,true)!==0x46546c67||v.getUint32(4,true)!==2||v.getUint32(8,true)!==v.byteLength||v.getUint32(16,true)!==0x4e4f534a)throw Error('Nieprawidłowy plik GLB 2.0.');
 const len=v.getUint32(12,true);if(len>v.byteLength-20)throw Error('Nieprawidłowy nagłówek GLB.');
 const doc=JSON.parse(new TextDecoder().decode(new Uint8Array(buffer,20,len)).trim());
 const inspect=x=>{if(!x||typeof x!=='object')return;for(const [k,val] of Object.entries(x)){if(k==='uri'&&typeof val==='string'&&!val.startsWith('data:'))throw Error('Model odwołuje się do zewnętrznych plików. Użyj samodzielnego GLB.');inspect(val);}};
 inspect(doc);return doc;
}
function Model({buffer,onError}){
 const ref=useRef(null);
 useEffect(()=>{
  const host=ref.current;let renderer,controls,scene,frame,observer,disposed=false,model;
  try{
   validateGlb(buffer);
   scene=new THREE.Scene();scene.background=new THREE.Color(0x171b25);
   const camera=new THREE.PerspectiveCamera(45,1,0.01,100000);
   renderer=new THREE.WebGLRenderer({antialias:true});renderer.setPixelRatio(Math.min(window.devicePixelRatio,2));host.appendChild(renderer.domElement);
   controls=new OrbitControls(camera,renderer.domElement);controls.enableDamping=true;
   scene.add(new THREE.HemisphereLight(0xffffff,0x596079,2.4));
   const light=new THREE.DirectionalLight(0xffffff,2.5);light.position.set(3,5,4);scene.add(light);
   const resize=()=>{const w=host.clientWidth,h=host.clientHeight||340;if(!w)return;renderer.setSize(w,h);camera.aspect=w/h;camera.updateProjectionMatrix();};
   observer=new ResizeObserver(resize);observer.observe(host);resize();
   new GLTFLoader().parse(buffer,'',g=>{
    if(disposed){g.scene.traverse(clean);return;}
    model=g.scene;scene.add(model);
    const box=new THREE.Box3().setFromObject(model),center=box.getCenter(new THREE.Vector3()),size=box.getSize(new THREE.Vector3()).length()||1;
    controls.target.copy(center);camera.position.copy(center).add(new THREE.Vector3(size,size*.7,size));camera.near=size/1000;camera.far=size*100;camera.updateProjectionMatrix();controls.update();
   },e=>{if(!disposed)onError(String(e));});
   const draw=()=>{frame=requestAnimationFrame(draw);controls.update();renderer.render(scene,camera);};draw();
  }catch(e){onError(String(e));}
  function clean(o){o.geometry?.dispose();for(const m of (Array.isArray(o.material)?o.material:[o.material]))if(m){for(const v of Object.values(m))if(v?.isTexture)v.dispose();m.dispose();}}
  return()=>{disposed=true;cancelAnimationFrame(frame);observer?.disconnect();model?.traverse(clean);controls?.dispose();renderer?.dispose();renderer?.domElement.remove();};
 },[buffer]);
 return <div ref={ref} style={{width:'100%',height:360,overflow:'hidden'}} aria-label="Podgląd modelu 3D"/>;
}
export function MediaViewer({perform,busy}){
 const [file,setFile]=useState(null),[error,setError]=useState(''),[audio,setAudio]=useState('');
 useEffect(()=>()=>{if(audio)URL.revokeObjectURL(audio);},[audio]);
 async function pick(){await perform(async()=>{
  const path=await invoke('pick_file',{kind:'media'});if(!path)return;
  const buffer=await invoke('read_media_file',{path});const ext=path.split('.').pop().toLowerCase();
  setError('');setAudio('');setFile({path,buffer,ext});
  if(ext!=='glb')setAudio(URL.createObjectURL(new Blob([buffer],{type:({wav:'audio/wav',ogg:'audio/ogg',mp3:'audio/mpeg',flac:'audio/flac'})[ext]})));
 });}
 return <section className="panel settings-panel"><h2>Podgląd 3D i audio</h2>
  <p>Otwórz samodzielny model GLB lub dźwięk WAV, OGG, MP3, FLAC. Pliki z RPF możesz wcześniej wyeksportować.</p>
  <button disabled={busy} onClick={pick}>Wybierz plik</button>
  {file&&<p><code>{file.path}</code></p>}
  {file?.ext==='glb'&&<><p>Przeciągnij, aby obrócić model. Kółko przybliża.</p><Model buffer={file.buffer} onError={setError}/></>}
  {audio&&<audio controls src={audio} onError={()=>setError('Przeglądarka nie obsługuje tego kodeka.')}/>}
  {error&&<p role="alert">{error}</p>}
 </section>;
}
