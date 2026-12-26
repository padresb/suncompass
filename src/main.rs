mod sun;
mod view;
use std::{io, sync::mpsc::RecvTimeoutError, time::{Instant,Duration}};
use violet::{CITIES, location::{Point,Location}, time, Screen, device::*, faceplate::Typography};
use sun::{Day,local_day};

// Approximate city centers, in the same order as violet::CITIES.
const CENTERS:[(f64,f64);CITIES.len()] = [
    (37.775,-122.419), (37.805,-122.272), (34.052,-118.244), (47.606,-122.332),
    (40.713,-74.006), (41.878,-87.630), (30.267,-97.743), (25.762,-80.192),
    (39.739,-104.990), (42.360,-71.059), (21.307,-157.858), (61.218,-149.900),
    (19.433,-99.133), (51.507,-0.128), (48.857,2.352), (52.520,13.405),
    (35.676,139.650), (-33.869,151.209), (19.076,72.878), (30.044,31.236),
];

fn center(i:usize) -> Point {
    let (lat,lon) = CENTERS[i];
    Point {lat,lon}
}

#[derive(Debug,Clone,Copy,PartialEq)]
enum Action { Select, Clock, Device, City(usize), Scrub, Shift(i64), Rise, Set, Back, Step(i32) }

struct App {
    city:usize,
    home:usize,
    fix:Option<(Point,bool)>,
    day:Day,
    selected:usize,
    live:bool,
    picking:bool,
    asking:Option<Instant>,
    notice:&'static str,
    pressed:Option<Action>,
    clock_set:bool,
}

impl App {
    fn new(home:usize,now:i64,clock_set:bool) -> Self {
        let home = if home<CITIES.len() {home} else {0};
        let tz = time::zone(home);
        let day = Day::new(center(home),tz,local_day(tz,now));
        let selected = day.at(now);
        Self { city:home, home, fix:None, day, selected, live:true, picking:false,
               asking:None, notice:"", pressed:None, clock_set }
    }
    fn tz(&self) -> &'static str { time::zone(self.city) }
    fn local(&self,utc:i64) -> time::Local<'static> { time::local(self.tz(),utc).unwrap() }
    fn set_place(&mut self,city:usize,fix:Option<(Point,bool)>,now:i64) {
        // Preserve the instant when comparing cities. GPS has no time zone,
        // so a device fix uses the clock city configured in Settings.
        let instant = if self.live {now} else {self.day.utc(self.selected)};
        self.city=city;
        self.fix=fix;
        self.day=Day::new(fix.map_or_else(||center(city), |(p,_)|p),self.tz(),local_day(self.tz(),instant));
        self.selected=self.day.at(instant);
        self.picking=false;
        self.asking=None;
        self.notice="";
    }
    fn change_day(&mut self,day:i64) {
        let loc = self.local(self.day.utc(self.selected));
        let point = self.fix.map_or_else(||center(self.city),|(p,_)|p);
        self.day=Day::new(point,self.tz(),day);
        // Keep the clock reading, or advance to the first available time
        // after a skipped hour.
        let minute = loc.hour*60+loc.minute;
        self.selected=(0..self.day.path.len()).find(|&i| {
            let t=self.local(self.day.utc(i));
            t.hour*60+t.minute>=minute
        }).unwrap_or(self.day.path.len()-1);
    }
    fn tick(&mut self,now:i64) {
        if self.live {
            let day=local_day(self.tz(),now);
            if self.day.day!=day { self.change_day(day); }
            self.selected=self.day.at(now);
        }
    }
    fn location(&mut self,fix:Location,now:i64) {
        if self.asking.is_none() { return; }
        self.notice = match fix {
            Location::Fix(p) | Location::TestFix(p) => {
                self.set_place(self.home,Some((p,matches!(fix,Location::TestFix(_)))),now);
                return;
            }
            Location::Acquiring if self.asking.unwrap().elapsed()<Duration::from_secs(30) => {
                self.notice="Finding your location…";
                return;
            }
            Location::Denied => "Permission denied. Choose a city.",
            _ => "No fix available. Choose a city.",
        };
        self.asking=None;
    }
    fn perform(&mut self,key:Action,now:i64) {
        match key {
            Action::Select => { self.picking=true; self.notice=""; }
            Action::Back => { self.picking=false; self.asking=None; self.notice=""; }
            Action::Clock => { self.live=true; self.tick(now); }
            Action::Device => {
                if self.asking.take().is_none() {
                    self.asking=Some(Instant::now());
                    self.notice="Finding your location…";
                } else { self.notice=""; }
            }
            Action::City(i) => self.set_place(i,None,now),
            Action::Shift(n) => { self.live=false; self.change_day(self.day.day+n); }
            Action::Rise | Action::Set => {
                let event=if key==Action::Rise { self.day.rise } else { self.day.set };
                if let Some((utc,_))=event {
                    self.live=false;
                    self.selected=self.day.at(utc+30);
                }
            }
            Action::Step(delta) => {
                self.live=false;
                self.selected=(self.selected as i32+delta).clamp(0,self.day.path.len() as i32-1) as usize;
            }
            Action::Scrub => {}
        }
    }
    fn down(&mut self,x:i32,y:i32) {
        self.pressed=view::hit(self,x,y);
        self.drag(x);
    }
    fn drag(&mut self,x:i32) -> bool {
        if self.pressed!=Some(Action::Scrub) { return false; }
        self.live=false;
        let i=((x.clamp(48,672)-48) as usize*(self.day.path.len()-1)+312)/624;
        let moved=i!=self.selected;
        self.selected=i;
        moved
    }
    fn up(&mut self,x:i32,y:i32,now:i64) {
        self.drag(x);
        let key=self.pressed.take();
        if let Some(k)=key.filter(|&k|view::hit(self,x,y)==Some(k)) { self.perform(k,now); }
    }
}

fn main() -> io::Result<()> {
    let mut screen=Screen::open()?;
    let mut canvas=screen.canvas();
    let events=violet::events()?;
    let fonts=Typography::load();
    let city=violet::sys("get time.city").trim().parse().unwrap_or(0);
    let mut a=App::new(city,time::now_utc(),time::network_time().is_some());
    let mut dirty=true;
    let mut foreground=true;
    loop {
        if dirty && foreground {
            view::draw(&a,&mut canvas,&fonts);
            screen.show_all(&canvas);
            dirty=false;
        }
        let wait=if !foreground { 3600 } else if a.asking.is_some() { 1 }
            else if a.live { 60-time::now_utc().rem_euclid(60) as u64 } else { 3600 };
        match events.recv_timeout(Duration::from_secs(wait)) {
            Ok(e) if e.kind==LIFECYCLE => {
                match e.value {
                    QUIT=>return Ok(()),
                    FOCUS_LOST=>{ foreground=false; a.pressed=None; },
                    FOCUS_GAINED=>{
                        foreground=true;
                        a.tick(time::now_utc());
                        a.clock_set=time::network_time().is_some();
                        dirty=true;
                    }
                    _=>{}
                }
            }
            Ok(e) if foreground && e.kind==TOUCH_DOWN => { a.down(e.x,e.y); dirty=true; }
            Ok(e) if foreground && e.kind==TOUCH_MOVE => { dirty|=a.drag(e.x); }
            Ok(e) if foreground && e.kind==TOUCH_UP => {
                a.up(e.x,e.y,time::now_utc());
                dirty=true;
            }
            Err(RecvTimeoutError::Timeout) if foreground => {
                let now=time::now_utc();
                if a.asking.is_some() { a.location(Location::read(),now); }
                a.tick(now);
                if !a.clock_set && a.live { a.clock_set=time::network_time().is_some(); }
                dirty=true;
            }
            Err(RecvTimeoutError::Disconnected) => return Ok(()),
            _=>{}
        }
    }
}
#[cfg(test)]
mod tests;
