import init,{evaluate}from './pkg/quest_session_desk.js';
try{await init();self.postMessage({type:'ready'});}catch(error){self.postMessage({type:'startup-error',message:String(error?.message??error)});}
self.onmessage=event=>{const{id,raw}=event.data;try{self.postMessage({type:'result',id,result:JSON.parse(evaluate(raw))});}catch(error){self.postMessage({type:'execution-error',id,message:String(error?.message??error)});}};
