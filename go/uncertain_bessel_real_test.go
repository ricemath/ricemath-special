package special

import (
	"errors"
	"math"
	"strings"
	"testing"
)

func realBesselForms() []struct {
	name, slope string
	call        func(float64, Measured) Result
} {
	return []struct {
		name, slope string
		call        func(float64, Measured) Result
	}{
		{"bessel_j_nu_u", "dj", BesselJNuU},
		{"bessel_y_nu_u", "dy", BesselYNuU},
		{"bessel_i_nu_u", "di", BesselINuU},
		{"bessel_k_nu_u", "dk", BesselKNuU},
		{"bessel_i_nu_scaled_u", "dis", BesselINuScaledU},
		{"bessel_k_nu_scaled_u", "dks", BesselKNuScaledU},
	}
}

// Given generated derivative references, when each supported form runs, then its
// propagated standard deviation agrees with the independent mpmath derivative.
func TestRealBesselUncertaintyReplay(t *testing.T) {
	table, err := repoTable(t, "tests/data/bessel_real/du.tsv")
	require(t, err == nil, err)
	checked := 0
	for _, form := range realBesselForms() {
		t.Run(form.name, func(t *testing.T) {
			count := 0
			for _, row := range table.Rows {
				col := func(key string) string { return row[table.Col(key)] }
				nu, x := num(col("nu")), num(col("x"))
				r := form.call(nu, Measured{x, 0.01})
				if r.Err != nil {
					var unsupported *NoValueError
					require(t, (form.slope == "dj" || form.slope == "dy") && errors.As(r.Err, &unsupported) && strings.HasPrefix(unsupported.Reason, "not supported"), row, r.Err)
					continue
				}
				require(t, r.Err == nil, row, r.Err)
				want := num(col(form.slope))
				require(t, math.Abs(r.StdDev-math.Abs(want)*0.01) <= 5e-13*math.Max(1, math.Abs(want))*0.01, row, r)
				require(t, len(r.Gradient) == 1 && r.StdDev == math.Abs(r.Gradient[0])*0.01, row, r)
				exact := form.call(nu, Exact(x))
				require(t, exact.Err == nil && exact.Value == r.Value && exact.StdDev == 0, row, exact)
				count++
				checked++
			}
			require(t, count > 15, form.name, count)
		})
	}
	require(t, checked > 200, checked)
}

// Given generated function values, when the Go forms run with exact x, then
// their nominal results agree with the independent references.
func TestRealBesselUncertaintyValues(t *testing.T) {
	forms := realBesselForms()
	for _, data := range []struct {
		file string
		cols []string
		base int
	}{
		{"jy", []string{"j", "y"}, 0},
		{"ik", []string{"i", "k", "is", "ks"}, 2},
	} {
		table, err := repoTable(t, "tests/data/bessel_real/"+data.file+".tsv")
		require(t, err == nil, err)
		checked := 0
		for _, row := range table.Rows {
			col := func(key string) string { return row[table.Col(key)] }
			nu, x := num(col("nu")), num(col("x"))
			if nu < -199 || x == 0 {
				continue
			}
			for i, column := range data.cols {
				if col(column) == "-" {
					continue
				}
				want := num(col(column))
				r := forms[data.base+i].call(nu, Exact(x))
				if r.Err != nil {
					var unavailable *UnavailableError
					if errors.As(r.Err, &unavailable) {
						require(t, math.IsInf(math.Abs(nu/x)*math.Abs(want), 0), row, r.Err)
						continue
					}
					require(t, data.base == 0 && errors.Is(r.Err, ErrNoValue), row, r.Err)
					continue
				}
				diff := math.Abs(r.Value - want)
				require(t, diff <= 1e-13*math.Abs(want) || (data.base == 0 && diff <= 1e-15), row, r)
				checked++
			}
		}
		require(t, checked > 100, data.file, checked)
	}
}

// Given invalid inputs or an unsupported slope, when a form runs, then it
// preserves the C/Rust validation order and error category, even for exact x.
func TestRealBesselUncertaintyErrors(t *testing.T) {
	for _, form := range realBesselForms() {
		t.Run(form.name, func(t *testing.T) {
			for _, sd := range []float64{-1, math.NaN(), math.Inf(1)} {
				var bad *BadStdDevError
				r := form.call(math.NaN(), Measured{math.NaN(), sd})
				require(t, errors.As(r.Err, &bad) && bad.Input == "x", r)
			}
			for _, nu := range []float64{201, -201, math.NaN(), math.Inf(1)} {
				var bad *InvalidInputError
				r := form.call(nu, Measured{-1, 0.01})
				require(t, errors.As(r.Err, &bad) && bad.Name == "nu", r)
			}
			for _, x := range []float64{-1, 100001, math.NaN(), math.Inf(1)} {
				var bad *InvalidInputError
				r := form.call(0.5, Measured{x, 0.01})
				require(t, errors.As(r.Err, &bad) && bad.Name == "x", r)
			}
			for _, sd := range []float64{0, 0.01} {
				require(t, errors.Is(form.call(0.5, Measured{0, sd}).Err, ErrNoValue), form.name)
				require(t, errors.Is(form.call(-200, Measured{1, sd}).Err, ErrNoValue), form.name)
			}
		})
	}
}

// Given half-integer orders in the supported region, when all six forms run,
// then their gradients agree with differences of the independently evaluated values.
func TestRealBesselUncertaintyNonWhole(t *testing.T) {
	for kind, form := range realBesselForms() {
		for _, nu := range []float64{-0.5, 0.5, 2.5} {
			x, h := 0.5, 1e-5
			r := form.call(nu, Measured{x, 0.01})
			require(t, r.Err == nil, form.name, nu, r)
			plus, ep := realBesselValue(kind, nu, x+h)
			minus, em := realBesselValue(kind, nu, x-h)
			require(t, ep == nil && em == nil, ep, em)
			want := (plus - minus) / (2 * h)
			require(t, math.Abs(r.Gradient[0]-want) < 1e-7*math.Max(1, math.Abs(want)), form.name, nu, r, want)
		}
	}
}

// Given a large argument, when scaled and unscaled forms run, then scaling
// preserves finite uncertainties while unscaled I reports overflow.
func TestRealBesselUncertaintyScaling(t *testing.T) {
	for _, nu := range []float64{-0.5, 0.5, 20, 200} {
		x := Measured{10000, 0.01}
		for _, call := range []func(float64, Measured) Result{BesselINuScaledU, BesselKNuScaledU} {
			r := call(nu, x)
			require(t, r.Err == nil && r.Value > 0 && r.StdDev > 0 && !math.IsInf(r.Value, 0) && !math.IsInf(r.StdDev, 0), nu, r)
		}
		require(t, errors.Is(BesselINuU(nu, x).Err, ErrNoValue), nu)
		r := BesselKNuU(nu, x)
		require(t, r.Err == nil && r.Value == 0 && r.StdDev == 0, nu, r)
	}
}
