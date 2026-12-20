// Windows 11 x64, ntdddisk.h DISK_PERFORMANCE_INFO. Metadata-only handles.
use core::mem::{size_of,zeroed};
use crate::H;

#[link(name="kernel32")]
extern "system" {
    fn CreateFileA(path:*const u8,access:u32,share:u32,sa:H,mode:u32,flags:u32,template:H)->H;
    fn CloseHandle(h:H)->i32;
    fn DeviceIoControl(h:H,code:u32,input:*const u8,n:u32,out:*mut u8,len:u32,used:*mut u32,ov:H)->i32;
    fn GetTickCount64()->u64;
}

#[repr(C)]
struct Perf {
    version:u32,kind:u32,query:u64,bytes_read:u64,bytes_written:u64,
    read_time:u64,write_time:u64,flush_time:u64,idle:u64,
    reads:u32,writes:u32,flushes:u32,queue:u32,splits:u32,
}
const _:()=assert!(size_of::<Perf>()==88);
#[derive(Clone,Copy)]
struct Disk { handle:H, prev:Option<(u64,u64)> }
const EMPTY:Disk=Disk{handle:0,prev:None};
static mut DRIVES:[Disk;2]=[EMPTY;2];
static mut RETRY:u64=0;

unsafe fn kind(h:H)->Option<usize> {
    // StorageDeviceSeekPenaltyProperty returns IncursSeekPenalty (false on SSD).
    let input=[7u32,0,0];
    let mut out=[0u8;12];
    let mut n=0;
    if DeviceIoControl(h,0x2D1400,input.as_ptr().cast(),12,out.as_mut_ptr(),12,&mut n,0)!=0 && n>=9 {
        return Some((out[8]!=0) as usize)
    }
    None
}

unsafe fn detect(drives:&mut [Disk;2]){
    let mut path=*b"\\\\.\\PhysicalDrive0\0";
    for id in 0..10 {
        if drives.iter().all(|d|d.handle!=0) { break }
        path[17]=b'0'+id;
        let h=CreateFileA(path.as_ptr(),0,3,0,3,0,0);
        if h == -1 {continue}
        let slot=kind(h);
        #[cfg(test)]
        println!("PhysicalDrive{id}: kind={slot:?}");
        if let Some(i)=slot {
            if drives[i].handle==0 {
                drives[i].handle=h;
                continue
            }
        }
        CloseHandle(h);
    }
}

fn active(old:(u64,u64),new:(u64,u64))->Option<u8> {
    let elapsed=new.0.checked_sub(old.0)?;
    let idle=new.1.checked_sub(old.1)?;
    if elapsed==0 || elapsed>100_000_000 {return None}
    Some(((elapsed.saturating_sub(idle)*100+elapsed/2)/elapsed) as u8)
}

impl Disk {
    unsafe fn read(&mut self)->Option<u8>{
        if self.handle==0 {return None}
        let mut p:Perf=zeroed();
        let mut n=0;
        let size=size_of::<Perf>() as u32;
        // IOCTL_DISK_GET_PERFORMANCE_INFO, DiskPerformanceTypeAllPriority.
        let params=[8u32,0];
        let ok=DeviceIoControl(self.handle,0x70224,params.as_ptr().cast(),8,
            core::ptr::addr_of_mut!(p).cast(),size,&mut n,0);
        if ok==0 {
            #[cfg(test)] println!("disk error {}", crate::GetLastError());
            CloseHandle(self.handle);
            *self=EMPTY;
            return None
        }
        if n<64 || p.query==0 {self.prev=None;return None}
        let now=(p.query,p.idle);
        #[cfg(test)] println!("disk query={} idle={}",p.query,p.idle);
        active(self.prev.replace(now)?,now)
    }
}

pub unsafe fn sample()->[Option<u8>;2] {
    let drives=&mut *core::ptr::addr_of_mut!(DRIVES);
    let now=GetTickCount64();
    if now>=RETRY && drives.iter().any(|d|d.handle==0) {
        detect(drives);
        RETRY=now+60_000;
    }
    [drives[0].read(),drives[1].read()]
}

pub unsafe fn reset(){
    for disk in &mut *core::ptr::addr_of_mut!(DRIVES) {
        if disk.handle!=0 {CloseHandle(disk.handle);}
        *disk=EMPTY;
    }
    RETRY=0;
}

#[test]
fn idle_deltas(){
    assert_eq!(active((10,4),(110,29)),Some(75));
    assert_eq!(active((10,4),(110,104)),Some(0));
    assert_eq!(active((10,4),(110,4)),Some(100));
    assert_eq!(active((10,4),(5,5)),None);
    assert_eq!(active((10,4),(10,4)),None);
}
#[test]
#[ignore]
fn live_disks(){
    unsafe {
        let _=sample();
        for _ in 0..3 {
            std::thread::sleep(std::time::Duration::from_secs(2));
            let pair=sample();
            println!("SSD/HDD {pair:?}");
            assert!(pair.iter().all(Option::is_some));
        }
        reset();
    }
}
