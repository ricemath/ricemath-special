package special

import "testing"

// Given oracle quantiles, both types satisfy every O, X and P fixture bound.
func TestBetaIncInvReplay(t *testing.T) {
	betaInvReplay[float64](t, 403)
	betaInvReplay[float32](t, 309)
}

func betaInvReplay[T Float](t *testing.T, rows int) {
	t.Helper()
	r := replay3(t, "beta_inc_inv", BetaIncInv[T])
	t.Logf("beta_inc_inv float32=%t: %+v", is32[T](), r)
	require(t, r.rows == rows && r.errorRows == 15, r)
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

// Given valid shapes, endpoint probabilities return exact endpoint quantiles.
func TestBetaIncInvEndpoints(t *testing.T) {
	for _, ab := range [][2]float64{{0.001, 1000}, {1000, 0.001}, {3, 5}} {
		for _, p := range []float64{0, 1} {
			x, err := BetaIncInv(ab[0], ab[1], p)
			require(t, err == nil && x == p, ab, p, x, err)
		}
	}
}

// Given invalid inputs, checks follow signature order, including at endpoints.
func TestBetaIncInvInvalidInputs(t *testing.T) {
	betaInputChecks(t, BetaIncInv[float64], "p")
}
