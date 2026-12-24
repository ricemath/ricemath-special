use ricemath_special::bessel_real::*;
fn main(){ for (nu,x) in [(-100.5,1.0),(-100.5,0.1),(0.5,3.7),(0.5,2.7),(1.0/3.0,2.0)] { println!("{nu} {x}: {:?} {:?}", bessel_j_nu(nu,x), bessel_y_nu(nu,x)); } }
