(()=>{
const main=document.getElementById("page"),STAMP=main.dataset.stamp,STAMP_URL=main.dataset.stampUrl;
const q=document.getElementById("q"),form=document.getElementById("search"),fav=document.getElementById("fav"),none=document.getElementById("none");
const cards=[...document.querySelectorAll(".card")],groups=[...document.querySelectorAll(".group")];
const saved=sessionStorage.getItem("rivet-q");if(saved!==null){q.value=saved;sessionStorage.removeItem("rivet-q")}
function favOnly(){return fav&&fav.getAttribute("aria-pressed")==="true"}
function filter(){
  const words=q.value.toLowerCase().trim().split(/\s+/).filter(Boolean);let any=false;
  for(const c of cards){const show=(!favOnly()||c.dataset.fav==="1")&&words.every(w=>c.dataset.text.includes(w));c.hidden=!show;any=any||show}
  for(const g of groups){g.hidden=!g.querySelector(".card:not([hidden])")}
  if(none)none.hidden=any||cards.length===0;
}
if(fav){const k=localStorage.getItem("rivet-fav");fav.setAttribute("aria-pressed",k===null?fav.dataset.default:k==="1"?"true":"false");
  fav.addEventListener("click",()=>{const on=!favOnly();fav.setAttribute("aria-pressed",on?"true":"false");localStorage.setItem("rivet-fav",on?"1":"0");filter()})}
q.addEventListener("input",filter);
function visible(){return cards.filter(c=>!c.hidden)}
q.addEventListener("keydown",e=>{if(e.key==="ArrowDown"){const v=visible();if(v.length){e.preventDefault();v[0].focus()}}});
document.addEventListener("keydown",e=>{
  const i=visible().indexOf(document.activeElement);if(i<0)return;const v=visible();
  if(e.key==="ArrowRight"||e.key==="ArrowDown"){e.preventDefault();(v[i+1]||v[i]).focus()}
  else if(e.key==="ArrowLeft"||e.key==="ArrowUp"){e.preventDefault();if(i===0)q.focus();else v[i-1].focus()}
  else if(e.key==="Escape"){q.focus()}
  else if(e.key.length===1&&!e.ctrlKey&&!e.metaKey&&!e.altKey){q.focus()}
});
form.addEventListener("submit",e=>{e.preventDefault();const t=q.value.trim();if(!t)return;
  const url=/^[a-z][a-z0-9+.-]*:\/\//i.test(t)?t:/^[^\s\/]+\.[a-z]{2,}(:\d+)?(\/\S*)?$/i.test(t)||/^localhost(:\d+)?(\/\S*)?$/i.test(t)?"https://"+t:null;
  location.href=url||form.dataset.search.replace("%s",encodeURIComponent(t))});
filter();
setInterval(async()=>{try{const r=await fetch(STAMP_URL,{cache:"no-store"});if(!r.ok)return;const s=(await r.text()).trim();if(s&&s!==STAMP){sessionStorage.setItem("rivet-q",q.value);location.reload()}}catch(_){}},2000);
})();
