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

// Given a uniform distribution, when inverted, its quantile equals the probability.
func TestBetaIncInvUniform(t *testing.T) {
	for _, p := range []float64{1e-100, 1e-30, 0.05, 0.25, 0.5, 0.95, 1 - 1e-6} {
		x, err := BetaIncInv(1, 1, p)
		require(t, err == nil && close(x, p, 64), p, x, err)
	}
}

// Given exchanged shapes and complementary probabilities, when inverted, quantiles sum to one.
func TestBetaIncInvSymmetry(t *testing.T) {
	for _, a := range []float64{2, 5} {
		for _, b := range []float64{2, 5} {
			for _, p := range []float64{0.25, 0.75} {
				x, err := BetaIncInv(a, b, p)
				require(t, err == nil, err)
				y, err := BetaIncInv(b, a, 1-p)
				require(t, err == nil && close(x, 1-y, 256), a, b, p, x, y, err)
			}
		}
	}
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
