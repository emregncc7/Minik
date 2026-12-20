// Places the widget on the left of the primary taskbar (Shell_TrayWnd).
// Process is per-monitor-v2 DPI aware (set in mainCRTStartup), so every
// rect below is in physical pixels; logical sizes scale by GetDpiForWindow.
use core::mem::zeroed;
use core::ptr::{null, null_mut};

#[repr(C)]
#[derive(Clone, Copy, PartialEq)]
struct Rect {left:i32, top:i32, right:i32, bottom:i32}
#[repr(C)]
struct MonitorInfo {size:u32, monitor:Rect, work:Rect, flags:u32}

#[link(name="user32")]
extern "system" {
    fn FindWindowA(class:*const u8, title:*const u8)->isize;
    fn IsWindowVisible(hwnd:isize)->i32;
    fn GetWindowRect(hwnd:isize, rect:*mut Rect)->i32;
    fn GetDpiForWindow(hwnd:isize)->u32;
    fn GetForegroundWindow()->isize;
    fn GetClassNameA(hwnd:isize, buf:*mut u8, len:i32)->i32;
    fn MonitorFromWindow(hwnd:isize, flags:u32)->isize;
    fn GetMonitorInfoW(monitor:isize, info:*mut MonitorInfo)->i32;
    fn SetWindowPos(hwnd:isize, after:isize, x:i32, y:i32, w:i32, h:i32, flags:u32)->i32;
    fn ShowWindow(hwnd:isize, cmd:i32)->i32;
    fn GetWindowLongPtrW(hwnd:isize, index:i32)->isize;
    fn GetWindow(hwnd:isize,cmd:u32)->isize;
    fn IsIconic(hwnd:isize)->i32;
}
#[link(name="advapi32")]
extern "system" {
    fn RegGetValueW(key:isize, sub:*const u16, value:*const u16, flags:u32,
        kind:*mut u32, data:*mut u32, len:*mut u32)->i32;
}

const fn wide<const N:usize>(s:&[u8;N])->[u16;N] {
    let mut out=[0u16;N];
    let mut i=0;
    while i<N {out[i]=s[i] as u16; i+=1}
    out
}

unsafe fn system_dark()->bool {
    const SUB:[u16;61]=wide(b"Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize\0");
    const VALUE:[u16;21]=wide(b"SystemUsesLightTheme\0");
    const HKCU:isize=0x8000_0001u32 as i32 as isize;
    let mut data:u32=1;
    let mut len:u32=4;
    // RRF_RT_REG_DWORD. On failure keep the light default.
    RegGetValueW(HKCU,SUB.as_ptr(),VALUE.as_ptr(),0x10,null_mut(),&mut data,&mut len)==0 && data==0
}

// True when the foreground window fills the primary monitor and is not the
// desktop or the shell itself (fullscreen game, video, presentation...).
unsafe fn covered(tray:isize, own:isize, fg:isize)->bool {
    if fg==0 || fg==own || fg==tray {return false}
    let mut name=[0u8;32];
    let n=GetClassNameA(fg,name.as_mut_ptr(),name.len() as i32).max(0) as usize;
    const SHELL:[&[u8];4]=[b"Progman",b"WorkerW",b"Shell_TrayWnd",b"Shell_SecondaryTrayWnd"];
    if SHELL.iter().any(|c|*c==&name[..n]) {return false}
    let primary=MonitorFromWindow(tray,2); // MONITOR_DEFAULTTONEAREST
    if primary==0 || MonitorFromWindow(fg,2)!=primary {return false}
    let mut info:MonitorInfo=zeroed();
    info.size=core::mem::size_of::<MonitorInfo>() as u32;
    let mut rect:Rect=zeroed();
    if GetMonitorInfoW(primary,&mut info)==0 || GetWindowRect(fg,&mut rect)==0 {return false}
    rect.left<=info.monitor.left && rect.top<=info.monitor.top
        && rect.right>=info.monitor.right && rect.bottom>=info.monitor.bottom
}

unsafe fn hide(hwnd:isize)->Option<(u32,bool)> {
    if IsWindowVisible(hwnd)!=0 {ShowWindow(hwnd,0);} // SW_HIDE, never activates
    None
}

#[cfg(test)]
pub unsafe fn bounds(hwnd:isize)->[i32;4] {
    let mut r=zeroed();
    assert_ne!(GetWindowRect(hwnd,&mut r),0);
    [r.left,r.top,r.right,r.bottom]
}

// Explorer can raise the taskbar without removing WS_EX_TOPMOST from us.
// GW_HWNDPREV walks towards the top; cap the walk if windows keep changing.
unsafe fn obscured(hwnd:isize,tray:isize)->bool {
    let mut w=hwnd;
    for _ in 0..128 {
        w=GetWindow(w,3);
        if w==0 {return false}
        if w==tray {return true}
    }
    false
}

#[cfg(test)]
#[test]
#[ignore]
fn inspect_minik(){
    unsafe {
        let h=FindWindowA(crate::CLASS.as_ptr(),null());
        let t=FindWindowA(b"Shell_TrayWnd\0".as_ptr(),null());
        assert!(h!=0 && t!=0);
        println!("minik={:?} tray={:?} visible={} minimized={} behindTray={} fullScreen={}",bounds(h),bounds(t),IsWindowVisible(h),IsIconic(h),obscured(h,t),covered(t,h,GetForegroundWindow()));
    }
}

// Exercise the real release window. Only Minik's own Z-order is changed.
#[cfg(test)]
#[test]
#[ignore]
fn recover_behind_tray(){
    unsafe {
        let h=FindWindowA(crate::CLASS.as_ptr(),null());
        let t=FindWindowA(b"Shell_TrayWnd\0".as_ptr(),null());
        assert!(h!=0 && t!=0 && !covered(t,h,GetForegroundWindow()));
        assert_eq!(bounds(h)[2]-bounds(h)[0],crate::paint::px(crate::WIDTH,GetDpiForWindow(t)));
        assert_ne!(SetWindowPos(h,t,0,0,0,0,0x213),0);
        assert!(obscured(h,t));
        for i in 1..=50 {
            std::thread::sleep(std::time::Duration::from_millis(100));
            if !obscured(h,t) && IsWindowVisible(h)!=0 && IsIconic(h)==0 {
                println!("Minik recovered after ~{} ms",i*100);
                return
            }
        }
        panic!("Minik did not return above taskbar");
    }
}

pub unsafe fn blocker(hwnd:isize)->isize {
    let tray=FindWindowA(b"Shell_TrayWnd\0".as_ptr(),null());
    let fg=GetForegroundWindow();
    if covered(tray,hwnd,fg) {fg} else {0}
}

// Called on the window thread after the fullscreen check.
pub unsafe fn place(hwnd:isize)->Option<(u32,bool)> {
    let tray=FindWindowA(b"Shell_TrayWnd\0".as_ptr(),null());
    if tray==0 || IsWindowVisible(tray)==0 {return hide(hwnd)}
    let mut bar:Rect=zeroed();
    if GetWindowRect(tray,&mut bar)==0 {return hide(hwnd)}
    let dpi=GetDpiForWindow(tray);
    if dpi==0 {return hide(hwnd)}
    let px=|v:i32| (v*dpi as i32+48)/96; // logical -> physical, rounded
    let (w,h,margin)=(px(crate::WIDTH),px(36),px(16));
    let bar_h=bar.bottom-bar.top;
    if bar_h<h || bar.left+margin+w>bar.right {return hide(hwnd)} // no room on the bar
    let x=bar.left+margin;
    let y=bar.top+(bar_h-h)/2;
    let mut cur:Rect=zeroed();
    let placed=GetWindowRect(hwnd,&mut cur)!=0
        && cur==Rect{left:x,top:y,right:x+w,bottom:y+h};
    let topmost=GetWindowLongPtrW(hwnd,-20) as usize & 8!=0; // GWL_EXSTYLE & WS_EX_TOPMOST
    if IsIconic(hwnd)!=0 {ShowWindow(hwnd,4);} // SW_SHOWNOACTIVATE
    if !placed || !topmost || IsWindowVisible(hwnd)==0 || obscured(hwnd,tray) {
        // HWND_TOPMOST; SWP_NOACTIVATE|SWP_SHOWWINDOW|SWP_NOOWNERZORDER
        SetWindowPos(hwnd,-1,x,y,w,h,0x0250);
        crate::InvalidateRect(hwnd,0,0);
    }
    Some((dpi,system_dark()))
}
