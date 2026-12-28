package special

import (
	"errors"
	"math"
	"testing"
)

func faddeevaCall[T Float](name string, a [3]T) (outRe, outIm T, outErr error) {
	var c Complex[T]
	var err error
	switch name {
	case "faddeeva_w":
		c, err = FaddeevaW(a[0], a[1])
	case "erf_complex":
		c, err = ErfComplex(a[0], a[1])
	case "erfc_complex":
		c, err = ErfcComplex(a[0], a[1])
	case "erfi_complex":
		c, err = ErfiComplex(a[0], a[1])
	case "voigt_profile":
		c.Re, err = VoigtProfile(a[0], a[1], a[2])
	case "voigt_profile_dx":
		c.Re, err = VoigtProfileDx(a[0], a[1], a[2])
	case "voigt_profile_dsigma":
		c.Re, err = VoigtProfileDsigma(a[0], a[1], a[2])
	case "voigt_profile_dgamma":
		c.Re, err = VoigtProfileDgamma(a[0], a[1], a[2])
	case "voigt_profile_u":
		r := VoigtProfileU(Measured{float64(a[0]), 0.01}, Measured{float64(a[1]), 0.01 * float64(a[1])},
			Measured{float64(a[2]), 0.01 * float64(a[2])})
		c.Re, err = T(r.StdDev), r.Err
	default:
		panic("unknown function " + name)
	}
	return c.Re, c.Im, err
}

func TestFaddeevaReplay(t *testing.T) { testFaddeevaReplay[float64](t); testFaddeevaReplay[float32](t) }

func testFaddeevaReplay[T Float](t *testing.T) {
	t.Helper()
	table, err := repoTable(t, "tests/data/faddeeva/faddeeva"+choose(is32[T](), "_f32", "")+".tsv")
	require(t, err == nil, err)
	require(t, len(table.Rows) > 500, "row count", len(table.Rows))
	for _, row := range table.Rows {
		col := func(key string) string { return row[table.Col(key)] }
		arg := func(key string) T {
			if v := col(key); v != "-" {
				return T(num(v))
			}
			return 0
		}
		re, im, ferr := faddeevaCall(col("function"), [3]T{arg("a1"), arg("a2"), arg("a3")})
		if col("error") != "-" {
			require(t, errors.Is(ferr, ErrNoValue), row, ferr)
			continue
		}
		require(t, ferr == nil, row, ferr)
		bound := num(col("k")) * eps[T]() * num(col("scale"))
		ok := math.Abs(float64(re)-num(col("o1"))) <= bound
		if o2 := col("o2"); o2 != "-" {
			ok = ok && math.Abs(float64(im)-num(o2)) <= bound
		}
		require(t, ok, row, re, im, bound)
	}
}

func TestFaddeevaInvalidInputs(t *testing.T) {
	var input *InvalidInputError
	_, err := FaddeevaW(math.NaN(), 1.0)
	require(t, errors.As(err, &input) && input.Name == "re", err)
	_, err = ErfComplex(1.0, math.Inf(1))
	require(t, errors.As(err, &input) && input.Name == "im", err)
	_, err = VoigtProfile(math.NaN(), 1.0, 1.0)
	require(t, errors.As(err, &input) && input.Name == "x", err)
	_, err = VoigtProfile(0.0, -1.0, 1.0)
	require(t, errors.As(err, &input) && input.Name == "sigma", err)
	_, err = VoigtProfile(0.0, 1.0, -1.0)
	require(t, errors.As(err, &input) && input.Name == "gamma", err)
	_, err = VoigtProfile(0.0, 0.0, 0.0)
	require(t, errors.Is(err, ErrNoValue), err)
	_, err = FaddeevaW(0.0, -30.0)
	require(t, errors.Is(err, ErrNoValue), err)
	r := VoigtProfileU(Measured{0, 0.1}, Measured{1, -1}, Measured{1, 0})
	require(t, r.Err != nil, "negative std_dev")
}
