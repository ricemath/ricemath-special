package special

import "testing"

// Given oracle quantiles, both types satisfy every O, X and P fixture bound.
func TestBetaIncInvReplay(t *testing.T) {
	betaReplay[float64](t, "beta_inc_inv", BetaIncInv[float64], 403)
	betaReplay[float32](t, "beta_inc_inv", BetaIncInv[float32], 309)
}

// Given invalid inputs, checks follow signature order, including at endpoints.
func TestBetaIncInvInvalidInputs(t *testing.T) {
	betaInputChecks(t, BetaIncInv[float64], "p")
}

// Given valid shapes, when endpoint probabilities are inverted, quantiles are exact.
func TestBetaIncInvEndpoints(t *testing.T) {
	for _, shapes := range [][2]float64{{0.001, 1000}, {1000, 0.001}, {3, 5}} {
		for _, p := range []float64{0, 1} {
			x, err := BetaIncInv(shapes[0], shapes[1], p)
			require(t, err == nil && x == p, shapes, p, x, err)
		}
	}
}
