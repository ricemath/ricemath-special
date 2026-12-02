package special_test

import (
	"errors"
	"fmt"

	special "github.com/ricemath/ricemath-special-rust/go"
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
