use crate::{App, Action, CITIES, sun::{self, Light, Sun}};
use violet::{Canvas, Rect, faceplate::{self as fp, studio as st, Typography}};
use Action::*;

const PAPER:u32=0xfff8f6f0;
const CARD:u32=0xffeae7dd;
const INK:u32=0xff182933;
const MUTED:u32=0xff515e65;
const SEA:u32=0xff132d43;
const BLUE:u32=0xff689ee8;
const GOLD:u32=0xffffb447;
const SUN:u32=0xffffdf86;
const DAY:u32=0xff96ced1;
const WHITE:u32=0xfff6f7f4;

fn color(light:Light) -> u32 {
    match light { Light::Blue=>BLUE, Light::Day=>DAY, Light::Golden=>GOLD, Light::Night=>SEA }
}
fn label(light:Light) -> &'static str {
    match light { Light::Blue=>"Blue hour", Light::Day=>"Daylight", Light::Golden=>"Golden hour", Light::Night=>"Night" }
}

pub fn hit(a:&App,x:i32,y:i32) -> Option<Action> {
    if !(0..720).contains(&x) || !(60..1512).contains(&y) { return None; }
    let (x,y)=(x/2,y/2);
    if a.picking {
        return match y {
            30..=80 if x<90=>Some(Back),
            87..=142=>Some(Device),
            162..=701=>Some(City(((y-162)/54*2+x/180) as usize)),
            _=>None,
        };
    }
    match y {
        32..=80 if x<86=>Some(Select),
        30..=77 if (240..310).contains(&x)=>Some(Clock),
        83..=126 if x<65=>Some(Shift(-1)),
        83..=126 if x>=295=>Some(Shift(1)),
        83..=126=>Some(Select),
        129..=177 if x<90=>Some(Step(-1)),
        129..=177 if x>=270=>Some(Step(1)),
        545..=626=>Some(Scrub),
        638..=704 if x<180=>Some(Rise),
        638..=704=>Some(Set),
        _=>None,
    }
}

fn small(c:&mut Canvas,f:&Typography,s:&str,x:f32,y:f32,ink:u32) {
    f.label_mid(c,fp::t().caption,s,x-70.,x+70.,y,ink);
}
fn medium(c:&mut Canvas,f:&Typography,s:&str,x:f32,y:f32,ink:u32) {
    st::words_centred(c,f,s,x,y,ink);
}
fn plate(c:&mut Canvas,x:f32,y:f32,w:f32,h:f32,ink:u32) {
    c.round_rect(st::rect(x,y,w,h),h.min(35.),ink);
}
fn point(deg:f64,r:f32) -> (f32,f32) {
    let a=deg.to_radians();
    (360.+r*a.sin() as f32,636.-r*a.cos() as f32)
}
fn sky(s:Sun) -> (f32,f32) {
    point(s.az,214.*(1.-s.alt.clamp(0.,90.) as f32/90.))
}
fn stroke(c:&mut Canvas,p:(f32,f32),q:(f32,f32),width:f32,col:u32) {
    c.line(p.0,p.1,q.0,q.1,width,col);
}

fn dial(a:&App,c:&mut Canvas,f:&Typography) {
    c.circle(360.,636.,270.,SEA);
    for r in [214.,143.,71.] {
        c.circle(360.,636.,r+1.5,0xff365267);
        c.circle(360.,636.,r-0.5,SEA);
    }
    for d in (0..360).step_by(5) {
        let major=d%30==0;
        let deg=d as f64;
        if d%90==0 { stroke(c,point(deg,0.),point(deg,212.),1.8,0xff375165); }
        stroke(c,point(deg,if major {198.}else{208.}),point(deg,215.),
            if major {3.} else {1.8},if major {0xffa5b8c3} else {0xff658499});
    }
    for (deg,l) in [(0.,"N"),(90.,"E"),(180.,"S"),(270.,"W")] {
        let (x,y)=point(deg,241.);
        small(c,f,l,x/2.,y/2.-8.,if deg==0. {GOLD} else {WHITE});
    }
    // Dotted rays to rise and set, solid ray to the selected direction.
    for (event,col) in [(a.day.rise,SUN),(a.day.set,0xffff946f)] {
        if let Some((_,s))=event {
            for r in (12..214).step_by(12) {
                let (x,y)=point(s.az,r as f32);
                c.circle(x,y,1.9,col);
            }
            let (x,y)=point(s.az,214.);
            c.circle(x,y,7.,col);
        }
    }
    let mut previous=None;
    for (i,s) in a.day.path.iter().copied().enumerate().step_by(4) {
        if s.alt<sun::HORIZON { previous=None; continue; }
        let p=sky(s);
        if let Some(q)=previous { stroke(c,q,p,4.,SUN); }
        if i%60==0 { c.circle(p.0,p.1,5.,WHITE); }
        previous=Some(p);
    }
    let s=a.day.path[a.selected];
    let above=s.alt>=sun::HORIZON;
    let p=sky(s);
    let ink=if above { GOLD } else { BLUE };
    stroke(c,(360.,636.),point(s.az,214.),2.8,ink);
    c.circle(360.,636.,5.,WHITE);
    c.circle(p.0,p.1,18.,SEA);
    c.circle(p.0,p.1,15.,ink);
    c.circle(p.0,p.1,10.,if above {SUN} else {SEA});
}

fn strip(a:&App,c:&mut Canvas,f:&Typography) {
    let last=a.day.path.len()-1;
    let x_for=|i:usize|48.+624.*i as f32/last as f32;
    for (l,x) in [(Light::Night,36.),(Light::Blue,117.),(Light::Golden,215.),(Light::Day,313.)] {
        c.circle((x-25.)*2.,1100.,7.,color(l));
        small(c,f,match l {Light::Night=>"Night",Light::Blue=>"Blue",Light::Golden=>"Golden",Light::Day=>"Day"},x+5.,542.,MUTED);
    }
    for u in 0..624 {
        let i=u*last/623;
        c.fill(Rect::new(48+u as i32,1136,49+u as i32,1176),color(sun::band(a.day.path[i].alt)));
    }
    for i in (0..=last).step_by(60) {
        let t=a.local(a.day.utc(i));
        let x=x_for(i);
        let major=t.hour%6==0;
        c.fill(Rect::new(x as i32,1176,x as i32+2,if major{1186}else{1181}),MUTED);
        if major || i==0 { small(c,f,&format!("{:02}",t.hour),x/2.,597.,MUTED); }
    }
    small(c,f,"24",336.,597.,MUTED);
    let marker=x_for(a.selected) as i32;
    c.round_rect(Rect::new(marker-9,1128,marker+9,1184),9.,INK);
    c.round_rect(Rect::new(marker-6,1131,marker+6,1181),6.,WHITE);
}

fn main_page(a:&App,c:&mut Canvas,f:&Typography) {
    let t=a.local(a.day.utc(a.selected));
    let s=a.day.path[a.selected];
    medium(c,f,"City",40.,35.,INK);
    crate::help::header_ink(c,f,"Sun Compass",crate::SUBTITLE,INK,MUTED);
    plate(c,255.,36.,50.,22.,if a.live {SEA} else {CARD});
    medium(c,f,"Now",280.,36.,if a.live {WHITE} else {INK});
    let place=match a.fix {Some((_,true))=>"Test fix",Some(_)=>"Device",None=>CITIES[a.city]};
    for (label,x) in [("‹",32.),("›",328.)] {
        plate(c,x-22.,84.,44.,40.,CARD);
        medium(c,f,label,x,93.,INK);
    }
    medium(c,f,&format!("{} · {}",place,t.date()),180.,93.,INK);
    for (l,x) in [("−1 min",45.),("+1 min",315.)] { small(c,f,l,x,144.,MUTED); }
    let line=format!("{} {}",t.time(),t.offset.name);
    let style=fp::Style {size:24.,line:30.,weight:550,..fp::t().heading};
    f.label_mid(c,style,&line,64.,296.,134.,INK);
    small(c,f,label(sun::band(s.alt)),180.,163.,MUTED);
    dial(a,c,f);
    let bearing=if s.alt.abs()>89.995 { "—".into() }
        else { format!("{:03}° {}",(s.az.round() as u32)%360,["N","NE","E","SE","S","SW","W","NW"][((s.az+22.5)/45.) as usize%8]) };
    let ratio=match sun::shadow(s.alt) {
        None=>"—".to_owned(),
        Some(r) if r>999.=>">999×".into(),
        Some(r)=>format!("{r:.2}×"),
    };
    for (x,desc,value) in [(64.,"Azimuth",bearing),(180.,"Altitude",format!("{:.1}°",s.alt)),(296.,"Shadow",ratio)] {
        plate(c,x-55.,464.,110.,62.,CARD);
        small(c,f,desc,x,472.,MUTED);
        medium(c,f,&value,x,494.,INK);
    }
    strip(a,c,f);
    for (x,detail,event,col) in [(94.,"Sunrise",a.day.rise,SUN),(266.,"Sunset",a.day.set,0xffff946f)] {
        plate(c,x-83.,636.,166.,65.,SEA);
        small(c,f,detail,x,645.,col);
        let text=event.map_or_else(||"—".to_owned(),|(ts,p)| format!("{}  {:03}°",a.local(ts+30).time(),p.az.round() as i32%360));
        medium(c,f,&text,x,669.,WHITE);
    }
    let info=if !a.clock_set { "Check the phone clock. Time isn’t synced." }
        else if a.fix.is_some() { "Location uses your Settings time zone." }
        else if a.day.rise.is_none() && a.day.set.is_none() {
            if s.alt>=sun::HORIZON { "Sun above horizon all day" } else { "Sun below horizon all day" }
        } else if a.live { "Drag the bar to find the gold bands." }
        else { "Tap Now to follow the live clock." };
    small(c,f,info,180.,719.,MUTED);
}

fn places(a:&App,c:&mut Canvas,f:&Typography) {
    medium(c,f,"Back",42.,49.,INK);
    st::name(c,f,"Choose a place",st::NAME_TOP);
    plate(c,10.,87.,340.,55.,SEA);
    medium(c,f,if a.asking.is_some() {"Cancel location"} else {"Use current location"},180.,104.,WHITE);
    for (i,name) in CITIES.iter().enumerate() {
        let x=94.+172.*(i%2) as f32;
        let y=162.+54.*(i/2) as f32;
        let active=i==a.city && a.fix.is_none();
        plate(c,x-83.,y,166.,50.,if active {SEA} else {CARD});
        medium(c,f,name,x,y+15.,if active {WHITE} else {INK});
    }
    small(c,f,if a.notice.is_empty() {"Coordinates stay on this device."} else {a.notice},180.,719.,MUTED);
}
pub fn draw(a:&App,c:&mut Canvas,f:&Typography) {
    c.fill(Rect::new(0,0,720,1600),PAPER);
    if a.picking { places(a,c,f); } else { main_page(a,c,f); }
    fp::home_indicator(c);
}
