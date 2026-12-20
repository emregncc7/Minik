#![cfg_attr(not(test), no_std)]
#![cfg_attr(not(test), no_main)]
#![windows_subsystem = "windows"]

mod gpu;
mod metrics;
mod paint;
mod placement;
mod palette;
mod percent;
mod pets;
mod load;
mod storage;
mod friends;
mod rate;
mod network;
mod tray;
mod schedule;
#[cfg(test)]
mod live;

use core::mem::zeroed;
use core::ptr::{addr_of_mut, null};

type H = isize;
type Proc = unsafe extern "system" fn(H,u32,usize,isize)->isize;

#[repr(C)]
struct WindowClass {
    style:u32, callback:Proc, class_bytes:i32, extra:i32, instance:H,
    icon:H, cursor:H, brush:H, menu:*const u8, name:*const u8,
}

#[repr(C)]
struct Message {
    hwnd:H, msg:u32, wp:usize, lp:isize, time:u32, x:i32, y:i32, private:u32,
}

#[link(name="kernel32")]
extern "system" {
    fn GetModuleHandleA(name:*const u8)->H;
    fn ExitProcess(code:u32)->!;
    fn CreateMutexA(sa:H,own:i32,name:*const u8)->H;
    fn GetLastError()->u32;
    fn Sleep(ms:u32);
}
#[link(name="user32")]
extern "system" {
    fn RegisterClassA(wc:*const WindowClass)->u16;
    fn CreateWindowExA(style:u32,class:*const u8,title:*const u8,flags:u32,x:i32,y:i32,w:i32,h:i32,parent:H,menu:H,instance:H,param:H)->H;
    fn DefWindowProcA(hwnd:H,msg:u32,w:usize,l:isize)->isize;
    fn FindWindowA(name:*const u8,title:*const u8)->H;
    fn PostMessageA(hwnd:H,msg:u32,w:usize,l:isize)->i32;
    fn GetMessageA(m:*mut Message,hwnd:H,first:u32,last:u32)->i32;
    fn DispatchMessageA(m:*const Message)->isize;
    fn PostQuitMessage(status:i32);
    fn SetCoalescableTimer(hwnd:H,id:usize,ms:u32,callback:H,slack:u32)->usize;
    fn KillTimer(hwnd:H,id:usize)->i32;
    fn InvalidateRect(hwnd:H,r:H,erase:i32)->i32;
    fn SetProcessDpiAwarenessContext(ctx:H)->i32;
    fn SetLayeredWindowAttributes(hwnd:H,key:u32,alpha:u8,flags:u32)->i32;
    fn MessageBoxW(owner:H,text:*const u16,title:*const u16,style:u32)->i32;
}

// Link the compiler's memory intrinsics statically. No redistributable DLL.
#[cfg(not(test))]
#[link(name="libvcruntime",kind="static")]
extern "C" {}

#[cfg(not(test))]
#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {unsafe {ExitProcess(2)}}

const CLASS:&[u8]=b"Minik.Taskbar.09BC96\0";
const KEY:u32 = 0x00FF00FF;
const WM_CLOSE:u32=0x10;
const WM_TIMER:u32=0x113;
const WM_PAINT:u32=15;
const WM_DESTROY:u32=2;
const WM_RESTORE_PANEL:u32=0x8001;
const WM_RECHECK:u32=0x8003;
const WIDTH:i32=502;

#[derive(Clone,Copy,PartialEq)]
struct Display {
    values:[Option<u8>;5],
    rates:Option<[u64;2]>,
    dpi:u32,
    dark:bool,
}
static mut SCREEN:Display=Display{values:[None;5],rates:None,dpi:96,dark:false};

// All messages run on the one window thread. Pass snapshots across Win32 calls.
unsafe fn tick(hwnd:H) {
    tray::ensure(hwnd);
    if tray::hidden() {return}
    let fg=placement::blocker(hwnd);
    if fg!=0 {
        schedule::cover(hwnd,fg);
        return
    }
    let fresh=schedule::resume(hwnd);
    let Some((dpi,dark))=placement::place(hwnd) else {return};
    let (cpu,ram)=metrics::sample();
    let [ssd,hdd]=storage::sample();
    let mut next=Display{values:[cpu,ram,gpu::sample(),ssd,hdd],rates:network::sample(),dpi,dark};
    if fresh {
        // Prime the delta counters without displaying the period spent asleep.
        next.values=[None,ram,None,None,None];
        next.rates=None;
    }
    schedule::observe(hwnd,&next);
    if next!=SCREEN {
        addr_of_mut!(SCREEN).write(next);
        InvalidateRect(hwnd,0,0);
    }
}

unsafe extern "system" fn window_proc(hwnd:H,msg:u32,w:usize,l:isize)->isize {
    match msg {
        WM_TIMER if w==1 && schedule::running() => tick(hwnd),
        WM_RECHECK if schedule::watching() => tick(hwnd),
        WM_RESTORE_PANEL => tray::show(hwnd),
        tray::CALLBACK => tray::event(hwnd,w,l),
        WM_PAINT => paint::draw(hwnd,SCREEN),
        0x7e => gpu::reset(), // WM_DISPLAYCHANGE
        WM_DESTROY => {schedule::pause(hwnd);tray::stop(hwnd);storage::reset();PostQuitMessage(0)},
        0x84 => return -1, // HTTRANSPARENT
        0x14 => return 1,
        _ if tray::restarted(hwnd,msg)=>{},
        _ => return DefWindowProcA(hwnd,msg,w,l),
    }
    0
}

#[cfg_attr(not(test),no_mangle)]
#[allow(non_snake_case)]
pub unsafe extern "system" fn mainCRTStartup() -> ! {
    SetProcessDpiAwarenessContext(-4);
    let name=CLASS.as_ptr();
    let lock=CreateMutexA(0,0,name);
    if lock==0 {ExitProcess(1)}
    if GetLastError()==183 {
        for _ in 0..25 {
            let prev=FindWindowA(name,null());
            if prev!=0 {
                PostMessageA(prev,WM_RESTORE_PANEL,0,0);
                let mut message=[0u16;120];
                for (dst,c) in message.iter_mut().zip("Minik zaten çalışıyor. Göstergeyi kapatmak istiyor musunuz?".encode_utf16()) {
                    *dst=c;
                }
                // Yes/No with No selected, so launching twice never silently exits.
                if MessageBoxW(0,message.as_ptr(),[77,105,110,105,107,0].as_ptr(),0x124)==6
                    && PostMessageA(prev,WM_CLOSE,0,0)==0 {ExitProcess(1)}
                ExitProcess(0)
            }
            Sleep(20);
        }
        ExitProcess(1)
    }
    let instance=GetModuleHandleA(null());
    let wc=WindowClass{style:0,callback:window_proc,class_bytes:0,extra:0,instance,
        icon:0,cursor:0,brush:0,menu:null(),name};
    if RegisterClassA(&wc)==0 {ExitProcess(1)}
    // WS_EX_NOACTIVATE | LAYERED | TOOLWINDOW | TRANSPARENT | TOPMOST
    let hwnd=CreateWindowExA(0x080800A8,name,b"Minik\0".as_ptr(),0x80000000,0,0,1,1,0,0,instance,0);
    if hwnd==0 || SetLayeredWindowAttributes(hwnd,KEY,255,1)==0 {ExitProcess(1)}
    tray::start(hwnd,instance);
    tick(hwnd);
    let mut msg:Message=zeroed();
    while GetMessageA(&mut msg,0,0,0)>0 { DispatchMessageA(&msg); }
    ExitProcess(0)
}
