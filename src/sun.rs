//! Geometric solar center relative to true north. No network or ephemeris.
//! Julian-century model following Meeus and NOAA's solar calculator.
//! Latitude north and longitude east are positive. All timestamps are UTC.
use violet::location::Point;
use violet::time;

#[derive(Debug, Copy, Clone)]
pub struct Sun { pub alt: f64, pub az: f64 }

pub fn position(point: Point, utc: i64) -> Sun {
    let t = (utc as f64/86400.0 - 10957.5)/36525.0;
    let l = (280.46646 + t*(36000.76983+0.0003032*t)).rem_euclid(360.).to_radians();
    let m = (357.52911 + t*(35999.05029-0.0001537*t)).to_radians();
    let e = 0.016708634-t*(0.000042037+0.0000001267*t);
    let center = m.sin()*(1.914602-t*(0.004817+0.000014*t))
        +(2.*m).sin()*(0.019993-0.000101*t)+(3.*m).sin()*0.000289;
    let omega = (125.04-1934.136*t).to_radians();
    let lambda = l+(center-0.00569-0.00478*omega.sin()).to_radians();
    let tilt = (23.+(26.+(21.448-t*(46.815+t*(0.00059-0.001813*t)))/60.)/60.
        +0.00256*omega.cos()).to_radians();
    let dec = (tilt.sin()*lambda.sin()).asin();
    let y = (tilt/2.).tan().powi(2);
    let eq = y*(2.*l).sin()-2.*e*m.sin()+4.*e*y*m.sin()*(2.*l).cos()
        -0.5*y*y*(4.*l).sin()-1.25*e*e*(2.*m).sin();
    let hour = (utc.rem_euclid(86400) as f64/240. + point.lon - 180.).to_radians()+eq;
    let lat = point.lat.to_radians();
    let east = -dec.cos()*hour.sin();
    let north = lat.cos()*dec.sin()-lat.sin()*dec.cos()*hour.cos();
    let up = lat.sin()*dec.sin()+lat.cos()*dec.cos()*hour.cos();
    Sun { alt: up.atan2(east.hypot(north)).to_degrees(),
          az: east.atan2(north).to_degrees().rem_euclid(360.) }
}

pub fn shadow(alt:f64) -> Option<f64> {
    if !(alt > 0. && alt <= 90.) { return None; }
    let length = 1./alt.to_radians().tan();
    length.is_finite().then_some(length.max(0.))
}

pub const HORIZON:f64 = -0.833;
#[derive(Clone,Copy,PartialEq,Debug)]
pub enum Light { Night, Blue, Golden, Day }
pub fn band(alt:f64) -> Light {
    if alt < -6. { Light::Night }
    else if alt < -4. { Light::Blue }
    else if alt < 6. { Light::Golden }
    else { Light::Day }
}

// Find the first instant whose wall date is the requested one. This also
// handles missing midnight and the repeated hour when the clocks change.
fn midnight(zone:&str, day:i64) -> i64 {
    let mut low = day*86400-16*3600;
    let mut high = day*86400+16*3600;
    while low < high {
        let mid = low+(high-low)/2;
        if mid + time::offset(zone,mid).map_or(0,|o|o.seconds) < day*86400 {
            low=mid+1;
        } else { high=mid; }
    }
    low
}

pub fn local_day(zone:&str, utc:i64) -> i64 {
    (utc + time::offset(zone,utc).map_or(0,|o|o.seconds)).div_euclid(86400)
}

pub struct Day {
    pub day: i64,
    pub start: i64,
    pub end: i64,
    pub path: Vec<Sun>,
    pub rise: Option<(i64,Sun)>,
    pub set: Option<(i64,Sun)>,
}
impl Day {
    pub fn new(point:Point, zone:&str, day:i64) -> Self {
        let start = midnight(zone,day);
        let end = midnight(zone,day+1);
        let mut path = Vec::with_capacity(1501);
        let (mut rise,mut set) = (None,None);
        let mut above = position(point,start-1).alt >= HORIZON;
        for instant in (start..=end).step_by(60) {
            let sun = position(point,instant);
            let now = sun.alt>=HORIZON;
            if now != above {
                let mut lo = (instant-60).max(start-1);
                let mut hi = instant;
                while hi-lo>1 {
                    let mid = (lo+hi)/2;
                    if (position(point,mid).alt>=HORIZON)==now { hi=mid; }
                    else { lo=mid; }
                }
                if hi<end {
                    let event = Some((hi,position(point,hi)));
                    if now { rise=event; } else { set=event; }
                }
                above=now;
            }
            if instant<end { path.push(sun); }
        }
        Self { day,start,end,path,rise,set }
    }
    pub fn at(&self,utc:i64) -> usize {
        ((utc.clamp(self.start,self.end-1)-self.start)/60) as usize
    }
    pub fn utc(&self,i:usize) -> i64 {
        self.start+60*i.min(self.path.len()-1) as i64
    }
}
