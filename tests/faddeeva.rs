//! probe
#![allow(missing_docs)]
use ricemath_special::faddeeva::*;
#[test] fn probe(){
 for (x,y) in [(0.5,0.5),(1e-9,1e-9),(3.0,1e-12),(0.3,1e-12),(0.3001,1e-9),(7.0,0.3),(10.0,0.5),(9.0,2.0),(0.0,5.0),(-2.0,-1.0),(12.0,1.0),(1.0,0.0)] {
  let w=faddeeva_w(x,y).unwrap(); println!("{x} {y} {:e} {:e}",w.0,w.1);
 }
 println!("V {:e} {:?} ", voigt_profile(0.5,1.0,0.5).unwrap(), voigt_profile_dsigma(0.5,1.0,0.5));
}
