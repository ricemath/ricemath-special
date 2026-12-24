package special

import (
	"errors"
	"math"
	"strconv"
	"testing"
)

func besselCall[T Float](name string, n int32, x T) (T, error) {
	u := uint32(max(n, 0))
	fill := func(f func(T, []T) error) (T, error) {
		out := make([]T, u+1)
		if err := f(x, out); err != nil {
			return 0, err
		}
		return out[u], nil
	}
	switch name {
	case "bessel_j0":
		return BesselJ0(x)
	case "bessel_j1":
		return BesselJ1(x)
	case "bessel_y0":
		return BesselY0(x)
	case "bessel_y1":
		return BesselY1(x)
	case "bessel_i0":
		return BesselI0(x)
	case "bessel_i1":
		return BesselI1(x)
	case "bessel_i0e":
		return BesselI0e(x)
	case "bessel_i1e":
		return BesselI1e(x)
	case "bessel_k0":
		return BesselK0(x)
	case "bessel_k1":
		return BesselK1(x)
	case "bessel_k0e":
		return BesselK0e(x)
	case "bessel_k1e":
		return BesselK1e(x)
	case "bessel_jn":
		return BesselJN(n, x)
	case "bessel_yn":
		return BesselYN(n, x)
	case "bessel_in":
		return BesselIN(n, x)
	case "bessel_ine":
		return BesselINe(n, x)
	case "bessel_kn":
		return BesselKN(n, x)
	case "bessel_kne":
		return BesselKNe(n, x)
	case "spherical_bessel_j":
		return SphericalBesselJ(u, x)
	case "spherical_bessel_y":
		return SphericalBesselY(u, x)
	case "bessel_j_fill":
		return fill(BesselJFill[T])
	case "bessel_y_fill":
		return fill(BesselYFill[T])
	case "bessel_i_fill":
		return fill(BesselIFill[T])
	case "bessel_ie_fill":
		return fill(BesselIeFill[T])
	case "bessel_k_fill":
		return fill(BesselKFill[T])
	case "bessel_ke_fill":
		return fill(BesselKeFill[T])
	}
	panic("unknown function " + name)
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
	p, _ := BesselJN(3, 2.0)
	require(t, j == -p, "J_3 is odd")
}
