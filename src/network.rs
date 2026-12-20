// SDK 26100, netioapi.h MIB_IF_ROW2, x64. Skip virtual, loopback and tunnel
// interfaces so that VPN traffic is not counted a second time.
use core::{mem::{size_of,offset_of}, ptr::null_mut};
#[repr(C)]
struct Row {
    luid:u64, metadata:[u8;1120], kind:u32, media:[u8;20],
    flags:u8,pad:[u8;3],status:u32, link:[u8;48],
    received:u64, receive_stats:[u64;8], sent:u64, send_stats:[u64;8],
}
#[repr(C)]
struct Table {count:u32,rows:[Row;0]}
const _:()={
    assert!(size_of::<Row>()==1352 && offset_of!(Table,rows)==8);
    assert!(offset_of!(Row,received)==1208 && offset_of!(Row,sent)==1280);
    assert!(offset_of!(Row,flags)==1152 && offset_of!(Row,status)==1156);
};
#[link(name="iphlpapi")]
extern "system" {
    fn GetIfTable2(table:*mut *mut Table)->u32;
    fn FreeMibTable(table:*mut Table);
}
#[link(name="kernel32")]
extern "system" {fn GetTickCount64()->u64;}

#[derive(Clone,Copy)]
struct Totals { key:u64, down:u64, up:u64, ms:u64 }
static mut PREV:Option<Totals>=None;

fn delta(old:Totals,new:Totals)->Option<[u64;2]> {
    let ms=new.ms.checked_sub(old.ms)?;
    if old.key!=new.key || !(100..=10_000).contains(&ms) {return None}
    let speed=|a:u64,b:u64| Some(b.checked_sub(a)?.checked_mul(1000)?/ms);
    Some([speed(old.down,new.down)?,speed(old.up,new.up)?])
}
pub unsafe fn sample()->Option<[u64;2]> {
    let mut t=null_mut();
    if GetIfTable2(&mut t)!=0 || t.is_null(){PREV=None;return None}
    let mut sum=Totals{key:0,down:0,up:0,ms:GetTickCount64()};
    let mut connected=false;
    let base=core::ptr::addr_of!((*t).rows).cast::<Row>();
    for i in 0..(*t).count as usize {
        let row=&*base.add(i);
        if row.status!=1 || row.flags&1==0 || matches!(row.kind,24|131) {continue}
        connected=true;
        sum.key^=row.luid;
        sum.down=sum.down.saturating_add(row.received);
        sum.up=sum.up.saturating_add(row.sent);
    }
    FreeMibTable(t);
    if !connected { PREV=None;return Some([0,0]) }
    let old=PREV;
    PREV=Some(sum);
    delta(old?,sum)
}

#[test]
fn rates() {
    let a=Totals{key:1,down:1000,up:2000,ms:3000};
    let b=Totals{ms:5500,down:6000,up:2250,..a};
    assert_eq!(delta(a,b),Some([2000,100]));
    assert_eq!(delta(a,Totals{key:2,..b}),None);
    assert_eq!(delta(a,Totals{up:0,..b}),None);
    assert_eq!(delta(a,a),None);
}
#[test]
#[ignore]
fn live_network(){
    unsafe{
        let _=sample();
        for _ in 0..3 {
            std::thread::sleep(std::time::Duration::from_secs(2));
            println!("download/upload B/s {:?}",sample().unwrap());
        }
    }
}
