package special_test

import (
	"fmt"

	special "ricemath.com/special"
)

func ExampleHyp1F1() {
	m := must1(special.Hyp1F1(1.0, 2.0, 1.0))
	_, err := special.Hyp1F1(51.0, 2.0, 1.0)
	fmt.Printf("M(1,2,1) = %.6f\n%v\n", m, err)
	// Output:
	// M(1,2,1) = 1.718282
	// invalid input a: must be finite with |a| <= 50
}

func ExampleHyp2F1() {
	f := must1(special.Hyp2F1(1.0, 1.0, 2.0, 0.5))
	u := must1(special.HyperU(0.5, 0.5, 1.0))
	fmt.Printf("F(1,1;2;0.5) = %.6f\nU(0.5,0.5,1) = %.6f\n", f, u)
	// Output:
	// F(1,1;2;0.5) = 1.386294
	// U(0.5,0.5,1) = 0.757872
}

func ExamplePolylog() {
	l := must1(special.Polylog(3.0, 0.5))
	f := must1(special.FermiDiracHalf(5.0))
	_, err := special.Polylog(2.5, 1.01)
	fmt.Printf("Li_3(0.5) = %.6f\nF_1/2(5) = %.6f\n%v\n", l, f, err)
	// Output:
	// Li_3(0.5) = 0.537213
	// F_1/2(5) = 8.844209
	// invalid input x: must be at most 1 (the value is complex above 1)
}
