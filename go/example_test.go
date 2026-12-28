package special_test

import (
	"errors"
	"fmt"

	special "ricemath.com/special"
)

func ExampleErf() {
	// docs:start
	value, err := special.Erf(-1e300)
	if err != nil {
		fmt.Printf("erf: %v\n", err)
		return
	}
	fmt.Printf("erf(-1e300) = %.10g\n", value)
	// docs:end

	// Output:
	// erf(-1e300) = -1
}

func ExampleBesselJN() {
	value, err := special.BesselJN(0, 1.0)
	if err != nil {
		fmt.Printf("bessel: %v\n", err)
		return
	}
	fmt.Printf("J0(1) = %.10g\n", value)
	_, err = special.BesselY0(0.0)
	fmt.Printf("Y0(0): no value = %v\n", errors.Is(err, special.ErrNoValue))
	// Output:
	// J0(1) = 0.7651976866
	// Y0(0): no value = true
}

func ExampleAiry() {
	v, err := special.Airy(0.0)
	if err != nil {
		fmt.Printf("airy: %v\n", err)
		return
	}
	fmt.Printf("Ai(0) = %.10g, Bi(0) = %.10g\n", v.Ai, v.Bi)
	// Output:
	// Ai(0) = 0.3550280539, Bi(0) = 0.6149266274
}

func ExampleErfcx() {
	value, err := special.Erfcx(-26.0)
	if err != nil {
		fmt.Printf("erfcx: %v\n", err)
		return
	}
	fmt.Printf("erfcx(-26) = %.10g\n", value)
	// Output:
	// erfcx(-26) = 7.657724931e+293
}

func ExampleGamma() {
	value, err := special.Gamma(1e-300)
	if err != nil {
		fmt.Printf("gamma: %v\n", err)
		return
	}
	fmt.Printf("gamma(1e-300) = %.10g\n", value)
	// Output:
	// gamma(1e-300) = 1e+300
}

func ExampleBetaInc() {
	value, err := special.BetaInc(1e-10, 1e-10, 0.0)
	if err != nil {
		fmt.Printf("beta_inc: %v\n", err)
		return
	}
	fmt.Printf("beta_inc(1e-10, 1e-10, 0) = %.10g\n", value)
	// Output:
	// beta_inc(1e-10, 1e-10, 0) = 0
}

func Example_errors() {
	// docs:start
	_, err := special.Gamma(171.625)
	fmt.Printf("gamma(171.625): no value = %t\n", errors.Is(err, special.ErrNoValue))
	var detail *special.NoValueError
	if errors.As(err, &detail) {
		fmt.Printf("reason: %s\n", detail.Reason)
		fmt.Printf("error: %v\n", err)
	}
	// docs:end

	// Output:
	// gamma(171.625): no value = true
	// reason: the result is not a finite value of the type
	// error: no value: the result is not a finite value of the type
}

func ExampleLambertW0() {
	value, err := special.LambertW0(1.0)
	fmt.Printf("W0(1) = %.10g %v\n", value, err)
	// Output:
	// W0(1) = 0.5671432904 <nil>
}

func ExampleVoigtProfile() {
	value, err := special.VoigtProfile(0.0, 1.0, 1.0)
	fmt.Printf("V(0) = %.10g %v\n", value, err)
	w := must1(special.FaddeevaW(1.0, 0.5))
	fmt.Printf("w(1+0.5i) = %.10g %.10g\n", w.Re, w.Im)
	// Output:
	// V(0) = 0.2087092805 <nil>
	// w(1+0.5i) = 0.3549003329 0.3428717191
}

func ExampleFresnelC() {
	c := must1(special.FresnelC(1.0))
	p := must1(special.Fresnel(2.5))
	si := must1(special.SinIntegral(1.0))
	_, err := special.CosIntegral(0.0)
	fmt.Printf("C(1) = %.6f\nS(2.5) = %.6f, C(2.5) = %.6f\nSi(1) = %.6f\nCi(0): %v\n", c, p.S, p.C, si, err)
	// Output:
	// C(1) = 0.779893
	// S(2.5) = 0.619182, C(2.5) = 0.457413
	// Si(1) = 0.946083
	// Ci(0): invalid input x: must be finite and greater than 0
}

func ExampleLog1pExp() {
	fmt.Printf("%.6f\n", special.Log1pExp(0.0))
	// Output: 0.693147
}

func ExampleLogit() {
	_, err := special.Logit(2.0)
	fmt.Println(err != nil)
	// Output: true
}

func ExampleZetaComplex() {
	z := must1(special.ZetaComplex(2.0, 0.0))
	t := must1(special.ZetaZero[float64](1))
	chi := must1(special.NewDirichletCharacter(4, 3))
	l := must1(special.DirichletL(2.0, 0.0, chi))
	_, err := special.ZetaComplex(1.0, 0.0)
	fmt.Printf("zeta(2) = %.6f\nfirst zero t = %.6f\nL(2, chi_4) = %.6f\nzeta(1): %v\n", z.Re, t, l.Re, err)
	// Output:
	// zeta(2) = 1.644934
	// first zero t = 14.134725
	// L(2, chi_4) = 0.915966
	// zeta(1): no value: zeta has a pole at s = 1
}

func ExampleChi2Cdf() {
	p, err := special.Chi2Cdf(2.0, 2.0)
	if err != nil {
		fmt.Printf("chi2: %v\n", err)
		return
	}
	fmt.Printf("chi2_cdf(2, 2) = %.10g\n", p)
	t := must1(special.StudentTPpf(0.975, 326.0))
	fmt.Printf("t(0.975, 326) = %.10g\n", t)
	_, err = special.Chi2Cdf(1.0, 0.0)
	fmt.Println(errors.Is(err, special.ErrInvalidInput))

	// Output:
	// chi2_cdf(2, 2) = 0.6321205588
	// t(0.975, 326) = 1.967267522
	// true
}
