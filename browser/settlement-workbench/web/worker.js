import init,{evaluate}from './pkg/banish_workbench.js';
try{await init();postMessage({type:'ready',catalog:JSON.parse(evaluate('{"operation":"catalog"}'))});}catch(e){postMessage({type:'failure',message:'WASM startup failed: '+e.message});}
onmessage=({data})=>{if(data.type!=='evaluate')return;try{postMessage({type:'result',raw:evaluate(data.request)});}catch(e){postMessage({type:'failure',message:'Rust evaluation failed: '+e.message});}};
