'use strict';
const {test} = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const {compare, csv} = require('./field_jitter.cjs');

function record(t, update = () => {}, length = 10) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(),'battle-jitter-'));
  t.after(() => fs.rmSync(dir,{recursive:true,force:true}));
  const frames = [];
  for (let j=0; j<length; j++) {
    const u = {i:1,s:'a',n:'One',m:100,x:80,y:80,w:12,d:8,gx:180,gy:80,f:0,k:[],a:'Moving',st:'Steady'};
    update(u,j);
    frames.push({type:'snap',clock:String(j),t:j*30,els:[u]});
  }
  frames.push({type:'end',t:(length-1)*30});
  fs.writeFileSync(path.join(dir,'tiny.snap'),frames.map(f=>JSON.stringify(f)).join('\n'));
  return dir;
}

test('sliding windows merge by elapsed time and count the four metre boundary',async t=>{
  const base=record(t,(u,j)=>{u.x+=j*0.5});
  const next=record(t,(u,j)=>{u.x+=j*0.6});
  const rows=await compare([base,next],'tiny',3);
  const [a,b]=rows;
  assert.equal(a.eligible_moving_240s_windows,2);
  assert.equal(a.moving_path_le_4m_windows,2);
  assert.equal(a.slow_episodes,1);
  assert.equal(a.slow_union_unit_seconds,270);
  assert.equal(b.moving_path_le_4m_windows,0);
  assert.equal(a.matched_moving_240s_windows,2);
  assert.equal(b.matched_slow_windows,0);
  assert.match(csv([['tiny',rows]],3),/ALL,baseline,3,30,/);
});

test('contact, a lost unit or a changed goal interrupts consecutive observations',async t=>{
  const base=record(t);
  for(const change of [{k:[[2,0]]},{m:0},{gx:181},{st:'Routing'},{a:'Idle'}]){
    const next=record(t,(u,j)=>{if(j===4) Object.assign(u,change)});
    const [a,b]=await compare([base,next],'tiny',5);
    assert.equal(b.eligible_moving_240s_windows,0);
    assert.equal(a.matched_moving_240s_windows,0);
    assert.equal(a.slow_episodes,1);
  }
});

test('shortest angular path, inclusive one metre distance, strict 165 degree cutoff',async t=>{
  const base=record(t,(u,j)=>{u.f=[179,-179,-14,166,-14,166][j];u.x+=j},6);
  const next=record(t,(u,j)=>{u.f=j%2?0:180;u.x+=j*1.1},6);
  const [a,b]=await compare([base,next],'tiny',1);
  assert.equal(a.near_heading_changes_gt_165deg,3);
  assert.equal(a.heading_runs_ge_3,1);
  assert.equal(a.matched_near_intervals,0);
  assert.equal(b.near_heading_changes_gt_165deg,0);
});

test('truncated histories and mismatched evaluations fail before a comparison is reported',async t=>{
  const base=record(t), next=record(t,undefined,8);
  await assert.rejects(compare([base,next],'tiny',1),/durations differ/);
  fs.writeFileSync(path.join(next,'tiny.json'),JSON.stringify({battles:[{scenario:'tiny',seed0:2,runs:1}]}));
  await assert.rejects(compare([base,next],'tiny',1),/matching single-seed/);
  fs.writeFileSync(path.join(base,'tiny.snap'),'');
  await assert.rejects(compare([base,next],'tiny',3),/incomplete/);
});
