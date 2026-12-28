package special

// Zeros of Bessel functions. Port of src/bessel_zeros.rs.

import "math"

const (
	besselZeroNMax = 100
	besselZeroKMax = 1000
)

type zeroKind int

const (
	zeroJ zeroKind = iota
	zeroY
	zeroJP
)

func besselZeroNotSupported(name string) error {
	return &InvalidInputError{Name: name, Reason: "not supported: outside n <= 100, 1 <= k <= 1000"}
}

func besselZeroBase(kind zeroKind, n uint32, x float64) (float64, error) {
	if kind == zeroY {
		return BesselYN(int32(n), x) //nolint:gosec // n is at most 100 here, checked by the caller.
	}
	return BesselJN(int32(n), x) //nolint:gosec // n is at most 100 here, checked by the caller.
}

func besselZeroDerivative(kind zeroKind, n uint32, x, v float64) (float64, error) {
	if n == 0 {
		b, err := besselZeroBase(kind, 1, x)
		return -b, err
	}
	lower, err := besselZeroBase(kind, n-1, x)
	return lower - float64(n)/x*v, err
}

func besselZeroEval(kind zeroKind, n uint32, x float64) (zv, zd float64, zErr error) {
	v, err := besselZeroBase(kind, n, x)
	if err != nil {
		return 0, 0, err
	}
	if kind != zeroJP {
		var dv float64
		dv, err = besselZeroDerivative(kind, n, x, v)
		return v, dv, err
	}
	d, err := besselZeroDerivative(zeroJ, n, x, v)
	if err != nil {
		return 0, 0, err
	}
	nx := float64(n) / x
	return d, -d/x - (1-nx*nx)*v, nil
}

func besselZeroRefine(kind zeroKind, n uint32, a, b float64, sa bool) (float64, error) {
	x := a + (b-a)/2
	for i := 0; i < 200; i++ {
		f, df, err := besselZeroEval(kind, n, x)
		if err != nil {
			return 0, err
		}
		if f == 0 {
			return x, nil
		}
		if (f > 0) == sa {
			a = x
		} else {
			b = x
		}
		next := x - f/df
		if !(next > a && next < b) {
			next = a + (b-a)/2
		}
		if math.Abs(next-x) <= 1.1e-16*x || (b-a) <= 2.2e-16*b {
			return next, nil
		}
		x = next
	}
	return 0, &NoConvergenceError{Reason: "the zero refinement did not converge"}
}

func besselZeroNext(kind zeroKind, n uint32, z float64) (float64, error) {
	a := z + 2
	fa, _, err := besselZeroEval(kind, n, a)
	if err != nil {
		return 0, err
	}
	sa := fa > 0
	for i := 0; i < 400; i++ {
		b := a + 0.5
		fb, _, err := besselZeroEval(kind, n, b)
		if err != nil {
			return 0, err
		}
		if (fb > 0) != sa {
			return besselZeroRefine(kind, n, a, b, sa)
		}
		a = b
	}
	return 0, &NoConvergenceError{Reason: "no sign change found"}
}

func besselZeroFirst(kind zeroKind, n uint32) float64 {
	switch kind {
	case zeroJ:
		return firstJ[n]
	case zeroY:
		return firstY[n]
	case zeroJP:
		return firstJP[n]
	}
	return firstJP[n]
}

func besselZero[T Float](kind zeroKind, n, k uint32) (T, error) {
	if n > besselZeroNMax {
		return 0, besselZeroNotSupported("n")
	}
	if k == 0 || k > besselZeroKMax {
		return 0, besselZeroNotSupported("k")
	}
	z := besselZeroFirst(kind, n)
	for i := uint32(1); i < k; i++ {
		var err error
		if z, err = besselZeroNext(kind, n, z); err != nil {
			return 0, err
		}
	}
	return T(z), nil
}

// BesselJZero returns the k-th positive zero of J_n, n <= 100, 1 <= k <= 1000.
func BesselJZero[T Float](n, k uint32) (T, error) { return besselZero[T](zeroJ, n, k) }

// BesselYZero returns the k-th positive zero of Y_n.
func BesselYZero[T Float](n, k uint32) (T, error) { return besselZero[T](zeroY, n, k) }

// BesselJPrimeZero returns the k-th positive zero of J_n'. For n = 0 the zero at x = 0 is not counted.
func BesselJPrimeZero[T Float](n, k uint32) (T, error) { return besselZero[T](zeroJP, n, k) }

// BesselJZeros fills out with the first len(out) zeros of J_n (at most 1000).
func BesselJZeros[T Float](n uint32, out []T) error {
	if n > besselZeroNMax {
		return besselZeroNotSupported("n")
	}
	if len(out) > besselZeroKMax {
		return besselZeroNotSupported("out")
	}
	z := 0.0
	for i := range out {
		if i == 0 {
			z = besselZeroFirst(zeroJ, n)
		} else {
			var err error
			if z, err = besselZeroNext(zeroJ, n, z); err != nil {
				return err
			}
		}
		out[i] = T(z)
	}
	return nil
}
