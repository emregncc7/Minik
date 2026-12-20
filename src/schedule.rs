use crate::{Display,H,KillTimer,PostMessageA,SetCoalescableTimer,WM_RECHECK};

const NORMAL:u32=2_000;
const QUIET:u32=4_000;
const FOREGROUND:u32=3;
const LOCATION:u32=0x800B;
type Callback=unsafe extern "system" fn(H,u32,H,i32,i32,u32,u32);

#[link(name="user32")]
extern "system" {
    fn SetWinEventHook(first:u32,last:u32,module:H,proc:Callback,pid:u32,tid:u32,flags:u32)->H;
    fn UnhookWinEvent(hook:H)->i32;
    fn GetWindowThreadProcessId(window:H,pid:*mut u32)->u32;
    fn ShowWindow(window:H,mode:i32)->i32;
}

// Owned exclusively by the message thread. Out-of-context callbacks run there too.
static mut PERIOD:u32=0;
static mut STREAK:u8=0;
static mut OWNER:H=0;
static mut COVER:H=0;
static mut FOCUS_HOOK:H=0;
static mut SIZE_HOOK:H=0;
static mut RECHECK:bool=false;

fn cadence(previous:u8,d:&Display)->(u8,u32) {
    let [cpu,_,gpu,ssd,hdd]=d.values;
    let quiet=matches!(cpu,Some(0..=15)) && gpu.unwrap_or(0)<=15
        && ssd.unwrap_or(0)<=10 && hdd.unwrap_or(0)<=10
        && matches!(d.rates,Some([down,up]) if down.saturating_add(up)<=256_000);
    let n=if quiet {(previous+1).min(3)} else {0};
    (n,if n==3 {QUIET} else {NORMAL})
}

unsafe fn set(hwnd:H,ms:u32) {
    if PERIOD==ms {return}
    if ms==0 {
        KillTimer(hwnd,1);
    } else if SetCoalescableTimer(hwnd,1,ms,0,250)==0 {
        if PERIOD==0 {crate::PostMessageA(hwnd,crate::WM_CLOSE,0,0);}
        return
    }
    PERIOD=ms;
}

pub unsafe fn running()->bool {PERIOD!=0}
pub unsafe fn watching()->bool {COVER!=0}
pub unsafe fn observe(hwnd:H,d:&Display) {
    let (n,ms)=cadence(STREAK,d);
    STREAK=n;
    set(hwnd,ms);
}

unsafe fn request_check() {
    if OWNER!=0 && !RECHECK {RECHECK=PostMessageA(OWNER,WM_RECHECK,0,0)!=0;}
}

unsafe extern "system" fn changed(hook:H,event:u32,window:H,obj:i32,child:i32,_:u32,_:u32) {
    if (hook==FOCUS_HOOK && event==FOREGROUND)
        || (hook==SIZE_HOOK && window==COVER && obj==0 && child==0) {
        request_check();
    }
}

unsafe fn unwatch() {
    OWNER=0;
    COVER=0;
    RECHECK=false;
    if FOCUS_HOOK!=0 {UnhookWinEvent(FOCUS_HOOK);FOCUS_HOOK=0;}
    if SIZE_HOOK!=0 {UnhookWinEvent(SIZE_HOOK);SIZE_HOOK=0;}
}

pub unsafe fn pause(hwnd:H) {
    set(hwnd,0);
    STREAK=0;
    unwatch();
}

pub unsafe fn resume(hwnd:H)->bool {
    let fresh=PERIOD==0 || COVER!=0;
    if COVER!=0 {unwatch();}
    if fresh {set(hwnd,NORMAL);}
    fresh
}

pub unsafe fn cover(hwnd:H,window:H) {
    RECHECK=false;
    if COVER==window && PERIOD==0 {return}
    unwatch();
    STREAK=0;
    OWNER=hwnd;
    COVER=window;
    ShowWindow(hwnd,0);
    // Only subscribe during fullscreen. Limit location events to its UI thread.
    // WINEVENT_OUTOFCONTEXT requires no DLL in the game.
    let thread=GetWindowThreadProcessId(window,core::ptr::null_mut());
    FOCUS_HOOK=SetWinEventHook(FOREGROUND,FOREGROUND,0,changed,0,0,0);
    if thread!=0 {SIZE_HOOK=SetWinEventHook(LOCATION,LOCATION,0,changed,0,thread,0);}
    if FOCUS_HOOK!=0 && SIZE_HOOK!=0 {
        set(hwnd,0);
        request_check(); // The foreground may have changed during registration.
    } else {
        // Recover on a later check if the desktop refuses event registration.
        unwatch();
        COVER=window;
        set(hwnd,QUIET);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const LOW:Display=Display{values:[Some(15),Some(93),None,Some(10),None],
        rates:Some([200_000,56_000]),dpi:96,dark:false};

    #[test]
    fn wait_three_samples_and_stay_quiet() {
        assert_eq!(cadence(0,&LOW),(1,NORMAL));
        assert_eq!(cadence(1,&LOW),(2,NORMAL));
        assert_eq!(cadence(2,&LOW),(3,QUIET));
        assert_eq!(cadence(3,&LOW),(3,QUIET));
    }

    #[test]
    fn activity_resets_immediately() {
        for (i,v) in [(0,16),(2,16),(3,11),(4,11)] {
            let mut d=LOW;
            d.values[i]=Some(v);
            assert_eq!(cadence(3,&d),(0,NORMAL));
        }
        for rates in [None,Some([256001,0]),Some([1,u64::MAX])] {
            assert_eq!(cadence(3,&Display{rates,..LOW}),(0,NORMAL));
        }
        let mut d=LOW;
        d.values[0]=None;
        assert_eq!(cadence(3,&d),(0,NORMAL));
    }
}
