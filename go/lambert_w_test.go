package special

import (
	"errors"
	"math"
	"os"
	"strings"
	"testing"
)

func lambertCall[T Float](name string, x T) (T, error) {
	switch name {
	case "lambert_w0":
		return LambertW0(x)
	case "lambert_wm1":
		return LambertWm1(x)
	case "wright_omega":
		return WrightOmega(x)
	case "lambert_w0_prime":
		return LambertW0Prime(x)
	case "lambert_wm1_prime":
		return LambertWm1Prime(x)
	case "wright_omega_prime":
		return WrightOmegaPrime(x)
	case "lambert_w0_branch":
		return LambertW0Branch(x)
	case "lambert_wm1_branch":
		return LambertWm1Branch(x)
	case "lambert_w0_prime_branch":
		return LambertW0PrimeBranch(x)
	case "lambert_wm1_prime_branch":
		return LambertWm1PrimeBranch(x)
	}
	m := Measured{Value: float64(x), StdDev: 0.01}
	var r Result
	switch name {
	case "lambert_w0_u":
		r = LambertW0U(m)
	case "lambert_wm1_u":
		r = LambertWm1U(m)
	case "wright_omega_u":
		r = WrightOmegaU(m)
	default:
		panic("unknown function " + name)
	}
	return T(r.StdDev), r.Err
}

func TestLambertReplay(t *testing.T) { testLambertReplay[float64](t); testLambertReplay[float32](t) }

func testLambertReplay[T Float](t *testing.T) {
	t.Helper()
	table, err := repoTable(t, "tests/data/lambert_w/lambert_w"+choose(is32[T](), "_f32", "")+".tsv")
	require(t, err == nil, err)
	require(t, len(table.Rows) > 150, "row count", len(table.Rows))
	for _, row := range table.Rows {
		col := func(key string) string { return row[table.Col(key)] }
		got, ferr := lambertCall(col("function"), T(num(col("x"))))
		if want := col("error"); want != "-" {
			require(t, expectedError(want, ferr), row, ferr)
			continue
		}
		require(t, ferr == nil, row, ferr)
		scale := num(col("scale"))
		bound := num(col("k")) * eps[T]() * scale
		okO := math.Abs(float64(got)-num(col("o"))) <= bound
		peer := num(col("peer"))
		okX := math.IsNaN(peer) || math.Abs(float64(got)-peer) <= math.Max(bound, 1e-8*scale)
		require(t, okO && okX, row, got, bound)
	}
}

func TestLambertInvalidInputs(t *testing.T) {
	var input *InvalidInputError
	_, err := LambertW0(math.NaN())
	require(t, errors.As(err, &input) && input.Name == "x", err)
	_, err = LambertW0(-0.5)
	require(t, errors.Is(err, ErrInvalidInput), err)
	_, err = LambertWm1(0.5)
	require(t, errors.Is(err, ErrInvalidInput), err)
	_, err = LambertWm1(0.0)
	require(t, errors.Is(err, ErrNoValue), err)
	_, err = LambertW0Branch(-1.0)
	require(t, errors.As(err, &input) && input.Name == "p", err)
	_, err = LambertW0Prime(-1 / math.E)
	require(t, errors.Is(err, ErrInvalidInput) || errors.Is(err, ErrNoValue), err)
	_, err = LambertWm1PrimeBranch(0.0)
	require(t, errors.Is(err, ErrNoValue), err)
	w, err := LambertW0(1.0)
	require(t, err == nil && math.Abs(w-0.5671432904097838) < 1e-15, w, err)
}

func TestLambertConstantsMatchRust(t *testing.T) {
	data, err := os.ReadFile(repoPath(t, "src/lambert_w_consts.rs"))
	require(t, err == nil, err)
	text := strings.ReplaceAll(string(data), "_", "")
	for _, lit := range []string{"0.36787944117144233", "-1.2428753672788363e-17"} {
		require(t, strings.Contains(text, lit), lit)
	}
}
