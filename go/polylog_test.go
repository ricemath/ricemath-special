package special

import (
	"errors"
	"math"
	"os"
	"strconv"
	"strings"
	"testing"
)

// The reference file of tests/ is read in place, with the tolerance of the Rust test.
func TestPolylogReplay(t *testing.T) {
	data, err := os.ReadFile("../tests/data/polylog/polylog.tsv")
	if err != nil {
		t.Fatal(err)
	}
	call := func(name string, s, x float64) (float64, error) {
		switch name {
		case "polylog":
			return Polylog(s, x)
		case "fermi_dirac":
			return FermiDirac(s, x)
		case "bose_einstein":
			return BoseEinstein(s, x)
		case "fermi_dirac_minus_half":
			return FermiDiracMinusHalf(x)
		case "fermi_dirac_half":
			return FermiDiracHalf(x)
		case "fermi_dirac_three_halves":
			return FermiDiracThreeHalves(x)
		}
		t.Fatalf("unknown function %s", name)
		return 0, nil
	}
	rows, skipped, worst := 0, 0, 0.0
	var bad []string
	for _, line := range strings.Split(string(data), "\n") {
		if line == "" || strings.HasPrefix(line, "#") || strings.HasPrefix(line, "function\t") {
			continue
		}
		f := strings.Split(line, "\t")
		if len(f) != 6 {
			t.Fatalf("bad row %q", line)
		}
		s, _ := strconv.ParseFloat(f[1], 64)
		x, _ := strconv.ParseFloat(f[2], 64)
		got, err := call(f[0], s, x)
		rows++
		ok := plRowOK(f, got, err, &skipped, &worst)
		if !ok {
			bad = append(bad, line+" -> "+strconv.FormatFloat(got, 'g', -1, 64)+" "+errString(err))
		}
	}
	if rows < 1500 || skipped >= 120 || len(bad) > 0 || worst >= 1e-13 {
		n := len(bad)
		if n > 20 {
			bad = bad[:20]
		}
		t.Fatalf("rows %d skipped %d bad %d worst %g\n%s", rows, skipped, n, worst, strings.Join(bad, "\n"))
	}
}

func plRowOK(f []string, got float64, err error, skipped *int, worst *float64) bool {
	var input *InvalidInputError
	var novalue *NoValueError
	switch {
	case f[3] == "NoValue" && errors.As(err, &novalue):
		return true
	case f[3] == "NS-OK" && errors.As(err, &novalue):
		*skipped++
		return strings.Contains(novalue.Reason, "not supported")
	case errors.As(err, &input):
		return f[3] == "InvalidInput:"+input.Name
	case (f[3] == "-" || f[3] == "NS-OK") && err == nil:
		o, _ := strconv.ParseFloat(f[4], 64)
		tol, _ := strconv.ParseFloat(f[5], 64)
		rel := math.Abs(got)
		if o != 0 {
			rel = math.Abs(got-o) / math.Abs(o)
		}
		*worst = math.Max(*worst, rel)
		return rel <= tol
	}
	return false
}

func errString(err error) string {
	if err == nil {
		return ""
	}
	return err.Error()
}

func TestPolylogInvalidInput(t *testing.T) {
	var input *InvalidInputError
	_, err := Polylog(2.5, 1.01)
	if !errors.As(err, &input) || input.Name != "x" {
		t.Fatal(err)
	}
	_, err = Polylog(1.0, 1.0)
	if !errors.As(err, &input) || input.Name != "s" {
		t.Fatal(err)
	}
	_, err = FermiDirac(-1.0, 0.0)
	if !errors.As(err, &input) || input.Name != "s" {
		t.Fatal(err)
	}
	_, err = BoseEinstein(0.5, 0.1)
	if !errors.As(err, &input) || input.Name != "x" {
		t.Fatal(err)
	}
	if y, err := FermiDiracHalf(5.0); err != nil || math.Abs(y-8.844208895242954) > 1e-12 {
		t.Fatal(y, err)
	}
}
