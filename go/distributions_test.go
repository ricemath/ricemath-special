package special

import (
	"errors"
	"math"
	"strconv"
	"strings"
	"testing"
)

func distCall(f string, a, b, c float64) (float64, error) {
	switch f {
	case "chi2_cdf":
		return Chi2Cdf(a, b)
	case "chi2_sf":
		return Chi2Sf(a, b)
	case "chi_square_quantile":
		return ChiSquareQuantile(a, b)
	case "chi_square_quantile_upper":
		return ChiSquareQuantileUpper(a, b)
	case "gamma_dist_cdf":
		return GammaDistCdf(a, b, c)
	case "gamma_dist_sf":
		return GammaDistSf(a, b, c)
	case "gamma_dist_quantile":
		return GammaDistQuantile(a, b, c)
	case "poisson_cdf":
		return PoissonCdf(a, b)
	case "poisson_sf":
		return PoissonSf(a, b)
	case "student_t_sf":
		return StudentTSf(a, b)
	case "student_t_ppf":
		return StudentTPpf(a, b)
	case "student_t_two_sided_quantile":
		return StudentTTwoSidedQuantile(a, b)
	case "f_quantile":
		return FQuantile(a, b, c)
	case "f_quantile_upper":
		return FQuantileUpper(a, b, c)
	case "binomial_sf":
		return BinomialSf(a, b, c)
	case "neg_binomial_cdf":
		return NegBinomialCdf(a, b, c)
	}
	panic("unknown function " + f)
}

func distNum(t *testing.T, s string) float64 {
	t.Helper()
	if s == "-" {
		return 0.5
	}
	v, err := strconv.ParseFloat(s, 64)
	if err != nil {
		t.Fatal(err)
	}
	return v
}

// Given the common distribution reference rows, when each function is replayed, then every row meets its tolerance and each invalid row names its argument.
func TestDistributionsReplay(t *testing.T) {
	data := string(repoFile(t, "tests/data/distributions/distributions.tsv"))
	counts := map[string]int{}
	for _, line := range strings.Split(data, "\n") {
		if line == "" || strings.HasPrefix(line, "#") || strings.HasPrefix(line, "function\t") {
			continue
		}
		f := strings.Split(line, "\t")
		if len(f) != 8 {
			t.Fatalf("bad row %q", line)
		}
		a, b, c := distNum(t, f[1]), distNum(t, f[2]), distNum(t, f[3])
		got, err := distCall(f[0], a, b, c)
		if f[7] != "-" {
			var in *InvalidInputError
			want := strings.TrimPrefix(f[7], "InvalidInput_")
			if !errors.As(err, &in) || in.Name != want {
				t.Errorf("%s: want InvalidInput %s, got %v", line, want, err)
			}
			continue
		}
		if err != nil {
			t.Errorf("%s: error %v", line, err)
			continue
		}
		want := distNum(t, f[4])
		tol := distNum(t, f[6])
		e := math.Abs(got)
		if want != 0 {
			e = math.Abs((got - want) / want)
		}
		if e > tol {
			t.Errorf("%s: got %g err %g tol %g", line, got, e, tol)
		}
		counts[f[0]]++
	}
	if len(counts) != 16 {
		t.Fatalf("functions replayed: %d", len(counts))
	}
}

// Given an invalid argument, when a function runs, then it returns an InvalidInputError, and an infinite quantile returns NoValueError.
func TestDistributionsInvalidInput(t *testing.T) {
	_, err := Chi2Cdf(1.0, 0.0)
	var in *InvalidInputError
	if !errors.As(err, &in) || in.Name != "k" || !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("got %v", err)
	}
	_, err = PoissonCdf(1.5, 2.0)
	if !errors.Is(err, ErrInvalidInput) {
		t.Fatalf("got %v", err)
	}
	_, err = StudentTPpf(1.0, 5.0)
	if !errors.Is(err, ErrNoValue) {
		t.Fatalf("got %v", err)
	}
}

// Given known values, when the identities are checked, then they hold, and float32 agrees with float64.
func TestDistributionsIdentities(t *testing.T) {
	v, err := StudentTPpf(0.5, 7.0)
	require(t, err == nil && v == 0, v, err)
	v, err = BinomialSf(10.0, 10.0, 0.5)
	require(t, err == nil && v == 0, v, err)
	v, err = BinomialSf(-1.0, 10.0, 0.5)
	require(t, err == nil && v == 1, v, err)
	a, err := StudentTTwoSidedQuantile(0.95, 9.0)
	b, err2 := StudentTPpf(0.975, 9.0)
	require(t, err == nil && err2 == nil && a == b, a, b)
	s32, err := Chi2Sf(float32(9), float32(4))
	s64, err2 := Chi2Sf(9.0, 4.0)
	require(t, err == nil && err2 == nil && math.Abs((float64(s32)-s64)/s64) < 1e-5, s32, s64)
}
