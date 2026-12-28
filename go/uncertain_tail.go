package special

import "math"

func expintOrder(v float64) uint32 {
	for i := uint32(0); i <= 1000; i++ {
		if sameBits(float64(i), v) {
			return i
		}
	}
	return 1001
}

var (
	fSfRule = nRule{
		plain: lift3(FSf[float64]),
		rule:  Rule{Names: []string{"d1", "d2", "x"}, Lo: []float64{0, 0, 0}, Hi: inf3},
		grad: func(v []float64, _ float64) []float64 {
			g := fGrad(v)
			for i := range g {
				g[i] = -g[i]
			}
			return g
		},
	}

	binomialCdfRule = nRule{
		plain: lift3(BinomialCdf[float64]),
		rule: Rule{
			Names: []string{"k", "n", "p"}, Lo: []float64{math.Inf(-1), math.Inf(-1), 0},
			Hi: []float64{math.Inf(1), math.Inf(1), 1},
		},
		grad: func(v []float64, _ float64) []float64 {
			k, n, p := v[0], v[1], v[2]
			if k < 0 || k >= n {
				return []float64{0, 0, 0}
			}
			return []float64{0, 0, -betaDensity(k+1, n-k, p, 1-p)}
		},
	}

	expintRule = nRule{
		plain: func(v []float64) (float64, error) { return ExpintEn[float64](expintOrder(v[0]), v[1]) },
		rule:  Rule{Names: []string{"n", "x"}, Lo: []float64{math.Inf(-1), 0}, Hi: inf2},
		grad: func(v []float64, _ float64) []float64 {
			k, x := expintOrder(v[0]), v[1]
			var slope float64
			if k == 0 {
				slope = -math.Exp(-x) * (1/x + 1/(x*x))
			} else if y, err := ExpintEn[float64](k-1, x); err != nil {
				slope = math.Inf(1)
			} else {
				slope = -y
			}
			return []float64{0, slope}
		},
	}

	expintE1Rule = nRule{
		plain: func(v []float64) (float64, error) { return ExpintE1[float64](v[0]) },
		rule:  Rule{Names: []string{"x"}, Lo: []float64{0}, Hi: []float64{math.Inf(1)}},
		grad:  func(v []float64, _ float64) []float64 { return []float64{-math.Exp(-v[0]) / v[0]} },
	}
)

// FSfU is FSf for measured inputs.
func FSfU(d1, d2, x Measured) Result { return fSfRule.u(d1, d2, x) }

// FSfPropagate is FSf for slices of values and standard deviations.
func FSfPropagate(value, stdDev []float64, corr [][]float64) Result {
	return fSfRule.propagate(value, stdDev, corr)
}

// BinomialCdfU is BinomialCdf for a measured p; k and n are exact.
func BinomialCdfU(k, n float64, p Measured) Result {
	return exactFirst(&binomialCdfRule, []float64{k, n}, []float64{p.Value}, []float64{p.StdDev}, nil)
}

// BinomialCdfPropagate is BinomialCdf for one-element slices for p, with an optional 1x1 correlation.
func BinomialCdfPropagate(k, n float64, value, stdDev []float64, corr [][]float64) Result {
	return exactFirst(&binomialCdfRule, []float64{k, n}, value, stdDev, corr)
}

// ExpintEnU is ExpintEn for a measured x; the order n is exact.
func ExpintEnU(n uint32, x Measured) Result {
	return exactFirst(&expintRule, []float64{float64(n)}, []float64{x.Value}, []float64{x.StdDev}, nil)
}

// ExpintEnPropagate is ExpintEn for one-element slices for x, with an optional 1x1 correlation.
func ExpintEnPropagate(n uint32, value, stdDev []float64, corr [][]float64) Result {
	return exactFirst(&expintRule, []float64{float64(n)}, value, stdDev, corr)
}

// ExpintE1U is ExpintE1 for a measured input.
func ExpintE1U(x Measured) Result { return expintE1Rule.u(x) }

// ExpintE1Propagate is ExpintE1 for slices of values and standard deviations.
func ExpintE1Propagate(value, stdDev []float64, corr [][]float64) Result {
	return expintE1Rule.propagate(value, stdDev, corr)
}
