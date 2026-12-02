package special

import "testing"

// Given oracle quantiles, both types satisfy every O, X and P fixture bound.
func TestBetaIncInvReplay(t *testing.T) {
	betaReplay[float64](t, "beta_inc_inv", BetaIncInv[float64], 403)
	betaReplay[float32](t, "beta_inc_inv", BetaIncInv[float32], 309)
}

// Given positive shapes, inversion followed by evaluation recovers the probability.
func TestBetaIncInvRoundTrip(t *testing.T) {
	for _, a := range []float64{0.5, 3, 40} {
		for _, b := range []float64{0.5, 3, 40} {
			for _, p := range []float64{1e-30, 0.05, 0.5, 0.95} {
				x, err := BetaIncInv(a, b, p)
				require(t, err == nil, err)
				q, err := BetaInc(a, b, x)
				require(t, err == nil && close(q, p, 256), a, b, p, x, q, err)
			}
		}
	}
}

// Given invalid inputs, checks follow signature order, including at endpoints.
func TestBetaIncInvInvalidInputs(t *testing.T) {
	betaInputChecks(t, BetaIncInv[float64], "p")
}
