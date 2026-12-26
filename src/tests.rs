use super::*;
use sun::{position,shadow,band,Light};

fn utc(year:i64,m:u32,d:u32,h:i64,min:i64) -> i64 {
    time::days_from_civil(year,m,d)*86400+h*3600+min*60
}

#[test]
fn colorado_reference_position_and_crossings() {
    // Reda & Andreas, Solar Position Algorithm for Solar Radiation
    // Applications, Table A5.1. Compare geometric altitude to the apparent
    // reference within 0.1 degree to allow for refraction and parallax.
    let point=Point{lat:39.742476,lon:-105.1786};
    let t=utc(2003,10,17,19,30)+30;
    let s=position(point,t);
    assert!((s.az-194.34024).abs()<0.1,"{s:?}");
    assert!((s.alt-(90.-50.11162)).abs()<0.1,"{s:?}");
    let day=Day::new(point,time::zone(8),time::days_from_civil(2003,10,17));
    assert!((day.rise.unwrap().0-utc(2003,10,17,13,12)-43).abs()<120);
    assert!((day.set.unwrap().0-utc(2003,10,18,0,20)-19).abs()<120);
}

#[test]
fn hemispheres_and_date_line() {
    let n=position(Point{lat:51.5,lon:0.},utc(2026,6,21,12,0));
    assert!((n.alt-61.94).abs()<0.1 && (n.az-180.).abs()<1.5);
    let s=position(Point{lat:-33.9,lon:0.},utc(2026,6,21,12,0));
    assert!((s.alt-32.66).abs()<0.1 && (s.az<1.5||s.az>358.5));
    let east=position(Point{lat:23.,lon:180.},utc(2026,9,21,4,5));
    let west=position(Point{lat:23.,lon:-180.},utc(2026,9,21,4,5));
    assert!((east.az-west.az).abs()<1e-9);
    assert!((east.alt-west.alt).abs()<1e-9);
}

#[test]
fn shadow_and_light_boundaries() {
    for alt in [-30.,-0.833,0.,91.,f64::NAN] { assert!(shadow(alt).is_none()); }
    assert!(shadow(0.001).unwrap()>50000.);
    assert!((shadow(45.).unwrap()-1.).abs()<1e-9);
    assert!(shadow(90.).unwrap()<1e-10);
    for (deg,b) in [(-6.01,Light::Night),(-6.,Light::Blue),(-4.,Light::Golden),(6.,Light::Day)] {
        assert_eq!(band(deg),b);
    }
}

#[test]
fn midnight_sun_and_polar_night_have_no_fake_crossings() {
    for (m,daytime) in [(6,true),(12,false)] {
        let d=Day::new(Point{lat:80.,lon:0.},time::zone(13),time::days_from_civil(2026,m,21));
        assert!(d.rise.is_none() && d.set.is_none());
        assert!(d.path.iter().all(|s|(s.alt>0.)==daytime && s.az.is_finite()));
    }
}

#[test]
fn daylight_transitions_keep_every_real_minute() {
    for (y,m,d,hours) in [(2026,3,8,23),(2026,11,1,25),(2026,6,21,24)] {
        let day=Day::new(center(2),time::zone(2),time::days_from_civil(y,m,d));
        assert_eq!(day.path.len(),hours*60);
        for i in 0..day.path.len() { assert_eq!(day.at(day.utc(i)),i); }
    }
    let mut a=App::new(2,utc(2026,3,7,10,30),true);
    a.change_day(a.day.day+1);
    assert_eq!(a.local(a.day.utc(a.selected)).time(),"3:00");
    let b=App::new(2,utc(2026,11,1,8,30),true);
    let first=b.local(b.day.utc(b.selected));
    let second=b.local(b.day.utc(b.selected+60));
    assert_eq!(first.time(),second.time());
    assert_ne!(first.offset.name,second.offset.name);
}

#[test]
fn scrub_clamps_and_all_minutes_can_be_reached() {
    let now=utc(2026,2,24,11,56);
    let mut a=App::new(13,now,true);
    a.down(48,1152);
    assert!(!a.live);
    assert_eq!(a.selected,0);
    a.drag(705);
    assert_eq!(a.selected,1439);
    a.drag(-20);
    assert_eq!(a.selected,0);
    a.up(360,1152,now);
    let midday=a.selected;
    a.tick(now+5000);
    assert_eq!(a.selected,midday);
    a.down(634,300);
    a.up(634,300,now);
    assert_eq!(a.selected,midday+1);
    a.perform(Action::Clock,now);
    assert!(a.live);
    assert_eq!(a.day.utc(a.selected),now);
    a.tick(now+86400);
    assert_eq!(a.day.utc(a.selected),now+86400);
}

#[test]
fn location_is_optional_and_cancelled_results_are_ignored() {
    let now=utc(2026,6,2,23,45);
    let mut a=App::new(2,now,true);
    a.perform(Action::Select,now);
    a.perform(Action::City(16),now);
    assert_eq!(a.city,16);
    assert_eq!(a.day.utc(a.selected),now);
    a.perform(Action::Select,now);
    a.perform(Action::Device,now);
    a.location(Location::Acquiring,now);
    assert!(a.asking.is_some());
    a.location(Location::Denied,now);
    assert!(a.picking && a.asking.is_none() && a.fix.is_none());
    a.perform(Action::Device,now);
    a.perform(Action::Back,now);
    a.location(Location::Fix(center(12)),now);
    assert_eq!(a.city,16);
    assert!(a.fix.is_none());
    a.perform(Action::Device,now);
    a.location(Location::TestFix(center(1)),now);
    assert_eq!(a.fix,Some((center(1),true)));
    assert_eq!(a.city,2);
    a.perform(Action::City(7),now);
    assert!(a.fix.is_none());
}

#[test]
fn city_buttons_and_time_zones_are_paired() {
    let now=utc(2026,12,25,10,30);
    let mut a=App::new(900,now,true);
    assert_eq!(a.city,0);
    for (i,name) in CITIES.iter().enumerate() {
        a.perform(Action::Select,now);
        let (x,y)=(180+360*(i%2) as i32,366+108*(i/2) as i32);
        a.down(x,y);a.up(x,y,now);
        assert_eq!(a.city,i,"{name}");
        assert!(a.day.rise.is_some() && a.day.set.is_some());
        assert_eq!(a.day.utc(a.selected),now);
    }
}

#[test]
fn real_dial_and_timeline_render_the_selected_minute() {
    let mut a=App::new(0,utc(2026,4,16,23,40),true);
    let mut c=violet::Canvas::new(720,1600);
    let f=Typography::load();
    for name in ["sundial","sundown","midnight","cities"] {
        match name {
            "sundown"=>a.perform(Action::Set,0),
            "midnight"=>a.selected=0,
            "cities"=>a.picking=true,
            _=>{}
        }
        view::draw(&a,&mut c,&f);
        if !a.picking {
            let marker=48+(624.*a.selected as f32/(a.day.path.len()-1) as f32) as usize;
            assert_eq!(c.px[1140*720+marker],0xfff6f7f4);
        }
        if let Some(dir)=std::env::var_os("SUN_FRAMES") {
            let mut image=vec![0u8;54];
            image[..2].copy_from_slice(b"BM");
            for (off,v) in [(2,54+720*1600*3u32),(10,54),(14,40),(18,720),(22,1600)] {
                image[off..off+4].copy_from_slice(&v.to_le_bytes());
            }
            image[26]=1;image[28]=24;
            for row in c.px.chunks(720).rev() {
                for px in row { image.extend_from_slice(&px.to_le_bytes()[..3]); }
            }
            std::fs::write(std::path::Path::new(&dir).join(format!("{name}.bmp")),image).unwrap();
        }
    }
}

#[test]
fn guide_and_now_have_independent_targets() {
    let now=utc(2026,4,16,23,40);
    let mut a=App::new(0,now,true);
    a.perform(Action::Set,now);
    let selected=a.selected;
    a.down(668,100);
    a.up(668,100,now);
    assert!(!a.live);
    assert_eq!(a.selected,selected);
    a.down(548,92);
    a.up(548,92,now);
    assert!(a.live);
    assert_eq!(a.day.utc(a.selected),now);
}
