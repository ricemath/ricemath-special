package special

import (
	"fmt"
	"math"
)

// Measured is a value with a standard deviation. StdDev has the unit of Value.
type Measured struct{ Value, StdDev float64 }

// BadStdDevError reports a negative, infinite or NaN standard deviation.
type BadStdDevError struct{ Input string }

func (e *BadStdDevError) Error() string {
	if e.Input == "" {
		return "std_dev is negative, infinite or NaN"
	}
	return "std_dev of input " + e.Input + " is negative, infinite or NaN"
}

// BadCorrelationError reports a correlation matrix that is not valid.
type BadCorrelationError struct{ Reason string }

func (e *BadCorrelationError) Error() string { return "correlation matrix " + e.Reason }

// UnavailableError reports an output that has no valid standard deviation.
type UnavailableError struct{ Reason string }

func (e *UnavailableError) Error() string { return "unavailable: " + e.Reason }

const noSlope = "slope of the output with respect to an input with std_dev > 0 is not finite"

// NewMeasured checks the standard deviation and returns the measured value.
func NewMeasured(value, stdDev float64) (Measured, error) {
	if err := checkSD("", stdDev); err != nil {
		return Measured{}, err
	}
	return Measured{value, stdDev}, nil
}

// Exact returns a measured value with StdDev zero.
func Exact(value float64) Measured { return Measured{Value: value} }

func checkSD(name string, s float64) error {
	if s >= 0 && !math.IsInf(s, 0) {
		return nil
	}
	return &BadStdDevError{Input: name}
}

// WarningNearLimit is the kind of a range warning.
const WarningNearLimit = "near_limit"

// Warning names an input whose nominal value plus or minus 2 standard deviations leaves its range.
type Warning struct{ Kind, Input string }

// String formats the warning as "near_limit: name".
func (w Warning) String() string { return w.Kind + ": " + w.Input }

// Result is the output of a propagation call.
type Result struct {
	Value, StdDev float64
	Gradient      []float64
	Warning       *Warning
	Err           error
}

// String formats the result as "value +/- std_dev" with the optional warning.
func (r Result) String() string {
	s := fmt.Sprintf("%v +/- %v", r.Value, r.StdDev)
	if r.Warning != nil {
		s += " (warning: " + r.Warning.String() + ")"
	}
	return s
}

// Rule describes the inputs of a function: names and open limits (nil Lo or Hi means none).
type Rule struct {
	Names  []string
	Lo, Hi []float64
}

func (r Rule) name(i int) string {
	if i < len(r.Names) {
		return r.Names[i]
	}
	return ""
}

func (r Rule) limits(i int) (lo, hi float64) {
	lo, hi = math.Inf(-1), math.Inf(1)
	if i < len(r.Lo) {
		lo = r.Lo[i]
	}
	if i < len(r.Hi) {
		hi = r.Hi[i]
	}
	return lo, hi
}

func at(m [][]float64, i, j int) float64 {
	if i < len(m) && j < len(m[i]) {
		return m[i][j]
	}
	return math.NaN()
}

// CheckCorrelation checks that r is symmetric, has a unit diagonal and is positive semidefinite.
func CheckCorrelation(r [][]float64) error {
	n := len(r)
	bad := func(s string) error { return &BadCorrelationError{Reason: s} }
	for i := 0; i < n; i++ {
		if !(math.Abs(at(r, i, i)-1) <= 1e-12) {
			return bad("has a diagonal other than 1")
		}
		for j := 0; j < i; j++ {
			if !(math.Abs(at(r, i, j)-at(r, j, i)) <= 1e-12 && math.Abs(at(r, i, j)) <= 1+1e-12) {
				return bad("is not symmetric or has an entry outside [-1, 1]")
			}
		}
	}
	l := make([][]float64, n)
	for i := range l {
		l[i] = make([]float64, n)
	}
	for j := 0; j < n; j++ {
		dj := at(r, j, j)
		for k := 0; k < j; k++ {
			dj -= l[j][k] * l[j][k] * l[k][k]
		}
		if dj < -1e-12 {
			return bad("is not positive semidefinite")
		}
		if dj < 1e-12 {
			dj = 0
		}
		l[j][j] = dj
		for i := j + 1; i < n; i++ {
			s := at(r, i, j)
			for k := 0; k < j; k++ {
				s -= l[i][k] * l[j][k] * l[k][k]
			}
			if dj == 0 {
				if math.Abs(s) > 1e-9 {
					return bad("is not positive semidefinite")
				}
			} else {
				l[i][j] = s / dj
			}
		}
	}
	return nil
}

// validate checks the standard deviations, the correlation matrix, the gradient length and the ranges.
func validate(rule Rule, x []Measured, corr [][]float64, g []float64) error {
	for i, m := range x {
		if err := checkSD(rule.name(i), m.StdDev); err != nil {
			return err
		}
	}
	if corr != nil {
		if len(corr) != len(x) {
			return &BadCorrelationError{Reason: "has the wrong size"}
		}
		if err := CheckCorrelation(corr); err != nil {
			return err
		}
	}
	if len(g) != len(x) {
		return &UnavailableError{Reason: "gradient has the wrong length"}
	}
	for i, m := range x {
		lo, hi := rule.limits(i)
		if !(m.Value > lo && m.Value < hi) {
			return &InvalidInputError{Name: rule.name(i), Reason: "outside the range of the function"}
		}
	}
	return nil
}

// variance is the sum over i, j of g[i] g[j] u[i] u[j] r[i][j] for inputs with StdDev above zero.
func variance(x []Measured, corr [][]float64, g []float64) float64 {
	var v float64
	for i := range x {
		for j := range x {
			si, sj := x[i].StdDev, x[j].StdDev
			if si <= 0 || sj <= 0 {
				continue
			}
			r := 0.0
			switch {
			case corr != nil:
				r = corr[i][j]
			case i == j:
				r = 1
			}
			v += g[i] * g[j] * si * sj * r
		}
	}
	return v
}

func standardDeviation(x []Measured, corr [][]float64, g []float64) (float64, bool) {
	v := variance(x, corr, g)
	if !math.IsInf(v, 0) && !math.IsNaN(v) {
		return math.Sqrt(math.Max(v, 0)), true
	}
	m := 0.0
	for i := range x {
		p := g[i] * x[i].StdDev
		if math.Abs(p) > m {
			m = math.Abs(p)
		}
	}
	if math.IsInf(m, 0) || math.IsNaN(m) {
		return 0, false
	}
	var scaled float64
	for i := range x {
		for j := range x {
			si, sj := x[i].StdDev, x[j].StdDev
			if si <= 0 || sj <= 0 {
				continue
			}
			r := 0.0
			switch {
			case corr != nil:
				r = corr[i][j]
			case i == j:
				r = 1
			}
			if r == 0 {
				continue
			}
			scaled += (g[i] * si / m) * (g[j] * sj / m) * r
		}
	}
	return m * math.Sqrt(math.Max(scaled, 0)), true
}

// Propagate combines the plain result y and the exact gradient g of the output with
// respect to the inputs x. A nil corr means independent inputs. Err is set for a bad
// standard deviation, a bad correlation matrix, an out-of-range nominal input or a
// slope that is not finite. Inputs with StdDev zero contribute nothing.
func Propagate(rule Rule, x []Measured, corr [][]float64, y float64, g []float64) Result {
	if err := validate(rule, x, corr, g); err != nil {
		return Result{Err: err}
	}
	res := Result{Value: y, Gradient: append([]float64(nil), g...)}
	for i, m := range x {
		if m.StdDev > 0 && (math.IsNaN(g[i]) || math.IsInf(g[i], 0)) {
			return Result{Err: &UnavailableError{Reason: noSlope}}
		}
		lo, hi := rule.limits(i)
		if res.Warning == nil && m.StdDev > 0 && (m.Value-2*m.StdDev <= lo || m.Value+2*m.StdDev >= hi) {
			res.Warning = &Warning{Kind: WarningNearLimit, Input: rule.name(i)}
		}
	}
	var ok bool
	res.StdDev, ok = standardDeviation(x, corr, g)
	if !ok || math.IsNaN(res.StdDev) || math.IsInf(res.StdDev, 0) {
		return Result{Err: &UnavailableError{Reason: noSlope}}
	}
	return res
}
