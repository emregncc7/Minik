// x64, Windows 11 SDK 26100, shared/d3dkmthk.h. No DXGI device or polling thread.
use core::mem::zeroed;

#[repr(C)]
#[derive(Clone, Copy)]
struct Adapter {handle:u32,luid:[u32;2],sources:u32,precise:i32}
#[repr(C)]
struct Enumeration {count:u32, adapters:*mut Adapter}
#[repr(C)]
struct Query {
    kind:u32, luid:[u32;2], process:usize, result:[u64;97], node:u32, reserved:u32,
}
const _:() = {
    assert!(core::mem::size_of::<Query>()==0x328);
    assert!(core::mem::offset_of!(Query,result)==24);
    assert!(core::mem::offset_of!(Query,node)==800);
};
#[link(name="gdi32")]
extern "system" {
    fn D3DKMTEnumAdapters2(list:*mut Enumeration)->i32;
    fn D3DKMTQueryStatistics(query:*mut Query)->i32;
    fn D3DKMTCloseAdapter(handle:*const u32)->i32;
}
#[link(name="kernel32")]
extern "system" {fn GetTickCount64()->u64;}

#[derive(Clone,Copy)]
struct Engine {luid:[u32;2],id:u32,prev:Option<u64>}
struct State {engines:[Engine;64],len:usize,last:u64,retry:u64}
static mut STATE:State=State{engines:[Engine{luid:[0;2],id:0,prev:None};64],len:0,last:0,retry:0};

impl State {
    unsafe fn detect(&mut self) {
        let mut adapters:[Adapter;16]=zeroed();
        let mut list=Enumeration{count:adapters.len() as u32,adapters:adapters.as_mut_ptr()};
        if D3DKMTEnumAdapters2(&mut list)<0 {return}
        for a in adapters.iter().take(list.count as usize) {
            let mut q:Query=zeroed();
            q.luid=a.luid;
            if D3DKMTQueryStatistics(&mut q)>=0 {
                let count=(q.result[0]>>32) as u32;
                for id in 0..count {
                    if self.len==self.engines.len(){break}
                    self.engines[self.len]=Engine{luid:a.luid,id,prev:None};
                    self.len+=1;
                }
            }
            D3DKMTCloseAdapter(&a.handle);
        }
    }
    unsafe fn read(&mut self)->Option<u8> {
        let now=GetTickCount64()*10_000;
        if self.len==0 {
            if now<self.retry {return None}
            self.detect();
            self.retry=now+600_000_000;
        }
        let elapsed=now.saturating_sub(self.last);
        self.last=now;
        let mut best=None;
        let mut valid=false;
        let mut lost=false;
        for engine in &mut self.engines[..self.len] {
            let mut q:Query=zeroed();
            q.kind=5;
            q.luid=engine.luid;
            q.node=engine.id;
            if D3DKMTQueryStatistics(&mut q)<0 {lost=true;engine.prev=None;continue}
            valid=true;
            let t=q.result[0];
            if let Some(diff)=engine.prev.replace(t).and_then(|p|t.checked_sub(p)) {
                best=best.max(Some(diff));
            }
        }
        if !valid || (lost && now>=self.retry) {self.len=0;}
        crate::load::busiest(best,elapsed)
    }
}

// Called only on the owner thread, outside dispatch of other messages.
pub unsafe fn sample()->Option<u8> {(*core::ptr::addr_of_mut!(STATE)).read()}

pub unsafe fn reset() {
    STATE.len=0;
    STATE.retry=0;
}

#[test]
#[ignore]
fn live_engines(){
    for _ in 0..6 {
        println!("GPU {:?}%",unsafe{sample()});
        std::thread::sleep(std::time::Duration::from_secs(1));
    }
}
