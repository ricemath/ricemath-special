package special

import (
	"errors"
	"math"
	"strconv"
	"testing"
)

func besselCall[T Float](name string, n int32, x T) (T, error) {
	u := uint32(max(n, 0))
	fill := func(f func(T, []T) error) func(int32, T) (T, error) {
		return func(_ int32, x T) (T, error) {
			out := make([]T, u+1)
			if err := f(x, out); err != nil {
				return 0, err
			}
			return out[u], nil
		}
	}
	one := func(f func(T) (T, error)) func(int32, T) (T, error) {
		return func(_ int32, x T) (T, error) { return f(x) }
	}
	spherical := func(f func(uint32, T) (T, error)) func(int32, T) (T, error) {
		return func(_ int32, x T) (T, error) { return f(u, x) }
	}
	table := map[string]func(int32, T) (T, error){
		"bessel_j0": one(BesselJ0[T]), "bessel_j1": one(BesselJ1[T]),
		"bessel_y0": one(BesselY0[T]), "bessel_y1": one(BesselY1[T]),
		"bessel_i0": one(BesselI0[T]), "bessel_i1": one(BesselI1[T]),
		"bessel_i0e": one(BesselI0e[T]), "bessel_i1e": one(BesselI1e[T]),
		"bessel_k0": one(BesselK0[T]), "bessel_k1": one(BesselK1[T]),
		"bessel_k0e": one(BesselK0e[T]), "bessel_k1e": one(BesselK1e[T]),
		"bessel_jn": BesselJN[T], "bessel_yn": BesselYN[T],
		"bessel_in": BesselIN[T], "bessel_ine": BesselINe[T],
		"bessel_kn": BesselKN[T], "bessel_kne": BesselKNe[T],
		"spherical_bessel_j": spherical(SphericalBesselJ[T]),
		"spherical_bessel_y": spherical(SphericalBesselY[T]),
		"bessel_j_fill":      fill(BesselJFill[T]), "bessel_y_fill": fill(BesselYFill[T]),
		"bessel_i_fill": fill(BesselIFill[T]), "bessel_ie_fill": fill(BesselIeFill[T]),
		"bessel_k_fill": fill(BesselKFill[T]), "bessel_ke_fill": fill(BesselKeFill[T]),
	}
	f, ok := table[name]
	if !ok {
		panic("unknown function " + name)
	}
	return f(n, x)
}

func TestBesselReplay(t *testing.T) { testBesselReplay[float64](t); testBesselReplay[float32](t) }

func testBesselReplay[T Float](t *testing.T) {
	t.Helper()
	file := "tests/data/bessel/bessel" + choose(is32[T](), "_f32", "") + ".tsv"
	table, err := repoTable(t, file)
	require(t, err == nil, err)
	require(t, len(table.Rows) > 200, "row count", len(table.Rows))
	for _, row := range table.Rows {
		col := func(key string) string { return row[table.Col(key)] }
		n, perr := strconv.ParseInt(col("n"), 10, 32)
		require(t, perr == nil, row)
		got, ferr := besselCall(col("function"), int32(n), T(num(col("x"))))
		if want := col("error"); want != "-" {
			require(t, expectedError(want, ferr), row, ferr)
			continue
		}
		require(t, ferr == nil, row, ferr)
		bound := num(col("k")) * eps[T]() * num(col("scale"))
		okO := math.Abs(float64(got)-num(col("o"))) <= bound
		okX := math.Abs(float64(got)-num(col("peer"))) <= math.Max(bound, 1e-9*num(col("scale")))
		require(t, okO && okX, row, got, bound)
	}
}

func TestBesselInvalidInputs(t *testing.T) {
	_, err := BesselJN(0, math.Inf(1))
	var input *InvalidInputError
	require(t, errors.As(err, &input) && input.Name == "x", err)
	_, err = BesselJN(100001, 1.0)
	require(t, errors.As(err, &input) && input.Name == "n", err)
	_, err = BesselY0(0.0)
	require(t, errors.Is(err, ErrNoValue), err)
	_, err = BesselK0(-1.0)
	require(t, errors.Is(err, ErrInvalidInput), err)
	err = BesselJFill(1.0, make([]float64, MaxBesselOrder+2))
	require(t, errors.As(err, &input) && input.Name == "out", err)
	j, err := BesselJN(3, -2.0)
	require(t, err == nil, err)
	p := must1(BesselJN(3, 2.0))
	require(t, j == -p, "J_3 is odd")
}
