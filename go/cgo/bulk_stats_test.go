//go:build cgo && ricemath_capi

package specialcgo

import (
	"errors"
	"math"
	"slices"
	"testing"

	special "ricemath.com/special"
)

// The rows of BULK-4, as in the C#, R and MATLAB tests: erf over a column with some NaN rows.
func statsInput(n int) []float64 {
	x := make([]float64, n)
	for i := range x {
		if i%7 == 3 {
			x[i] = math.NaN()
		} else {
			x[i] = float64(i+1)*0.004 - 2.0
		}
	}
	return x
}

func near(a, b, tol float64) bool { return math.Abs(a-b) <= tol*math.Max(1, math.Abs(b)) }

func newStats(t *testing.T, o StatsOptions) *Statistics {
	t.Helper()
	s, err := NewStatistics(o)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(s.Close)
	return s
}

// Given the BULK-4 rows, when CallArrayStats runs, then the values equal the plain call and the
// named fields equal a second pass over the good rows.
func TestCallArrayStatsFields(t *testing.T) {
	x := statsInput(500)
	plain, plainStatus, _ := CallArray("erf", x)
	var good []float64
	for i, v := range plain {
		if plainStatus[i] == 0 {
			good = append(good, v)
		}
	}
	st := newStats(t, StatsOptions{Summary: true, Limits: []float64{0, 0.5}, Bins: 8, HistLow: -1, HistHigh: 1})
	value, status, err := CallArrayStats("erf", st, 0, true, x)
	if err != nil {
		t.Fatal(err)
	}
	if !slices.EqualFunc(value, plain, func(a, b float64) bool {
		return math.Float64bits(a) == math.Float64bits(b)
	}) || !slices.Equal(status, plainStatus) {
		t.Fatal("values or statuses differ from the plain call")
	}
	var sum float64
	lo, hi := math.Inf(1), math.Inf(-1)
	var below0, atOrAbove int
	for _, v := range good {
		sum += v
		lo, hi = math.Min(lo, v), math.Max(hi, v)
		if v < 0 {
			below0++
		}
		if v >= 0.5 {
			atOrAbove++
		}
	}
	mean := sum / float64(len(good))
	var ss float64
	for _, v := range good {
		ss += (v - mean) * (v - mean)
	}
	sd := math.Sqrt(ss / float64(len(good)-1))
	sm := st.Summary
	if sm.Count != uint64(len(good)) || sm.Failed != uint64(len(x))-uint64(len(good)) {
		t.Errorf("counts %d %d", sm.Count, sm.Failed)
	}
	if !near(sm.Mean, mean, 1e-13) || !near(sm.StdDev, sd, 1e-12) {
		t.Errorf("mean %g/%g sd %g/%g", sm.Mean, mean, sm.StdDev, sd)
	}
	if sm.Min != lo || sm.Max != hi || plain[sm.MinRow] != sm.Min {
		t.Errorf("extremes %g %g", sm.Min, sm.Max)
	}
	if len(st.Limits) != 2 || st.Limits[0].Below != uint64(below0) || st.Limits[1].AtOrAbove != uint64(atOrAbove) {
		t.Errorf("limits %v", st.Limits)
	}
	checkHistogramAndStatisticsOnly(t, st, x, good)
}

func checkHistogramAndStatisticsOnly(t *testing.T, st *Statistics, x, good []float64) {
	t.Helper()
	h := st.Histogram
	total := h.Below + h.Above
	for _, c := range h.Counts {
		total += c
	}
	if total != uint64(len(good)) {
		t.Errorf("histogram total %d", total)
	}
	// With values false only the statistics are wanted.
	st2 := newStats(t, StatsOptions{Summary: true})
	v2, _, err := CallArrayStats("erf", st2, 0, false, x)
	if err != nil || len(v2) != 0 || st2.Summary.Count != st.Summary.Count {
		t.Errorf("values false: %v %v", len(v2), err)
	}
}

// Given two partial results, when Merge joins them, then the result equals the statistics of the
// joined data; different parts fail.
func TestStatisticsMerge(t *testing.T) {
	all := statsInput(300)
	opt := StatsOptions{Summary: true, Limits: []float64{0.25}, Bins: 5, HistLow: -1, HistHigh: 1}
	whole := newStats(t, opt)
	a, b := newStats(t, opt), newStats(t, opt)
	if _, _, err := CallArrayStats("erf", whole, 0, false, all); err != nil {
		t.Fatal(err)
	}
	if _, _, err := CallArrayStats("erf", a, 0, true, all[:120]); err != nil {
		t.Fatal(err)
	}
	if _, _, err := CallArrayStats("erf", b, 120, true, all[120:]); err != nil {
		t.Fatal(err)
	}
	if err := a.Merge(b); err != nil {
		t.Fatal(err)
	}
	if a.Summary.Count != whole.Summary.Count || a.Summary.Failed != whole.Summary.Failed ||
		!near(a.Summary.Mean, whole.Summary.Mean, 1e-13) || a.Summary.MinRow != whole.Summary.MinRow {
		t.Errorf("merge summary %+v vs %+v", *a.Summary, *whole.Summary)
	}
	if a.Limits[0] != whole.Limits[0] {
		t.Errorf("merge limits")
	}
	for i, c := range whole.Histogram.Counts {
		if a.Histogram.Counts[i] != c {
			t.Errorf("merge bin %d", i)
		}
	}
	if err := a.Merge(newStats(t, StatsOptions{})); !errors.Is(err, special.ErrBulkCall) {
		t.Errorf("different parts: %v", err)
	}
}

// Given groups and a bad histogram, then group summaries are counted and the bad options fail.
func TestStatisticsGroupsAndErrors(t *testing.T) {
	g := newStats(t, StatsOptions{Groups: []uint32{0, 1, 0, 1, 0, 1}})
	if _, _, err := CallArrayStats("erf", g, 0, true, []float64{0.1, 0.2, 0.3, 0.4, 0.5, 0.6}); err != nil {
		t.Fatal(err)
	}
	e1, _ := special.Erf(0.1)
	e3, _ := special.Erf(0.3)
	e5, _ := special.Erf(0.5)
	want := (e1 + e3 + e5) / 3
	if len(g.Groups) != 2 || g.Groups[0].Count != 3 || !near(g.Groups[0].Mean, want, 1e-14) {
		t.Errorf("groups %+v", g.Groups)
	}
	if _, err := NewStatistics(StatsOptions{Bins: 4, HistLow: 1, HistHigh: 0}); !errors.Is(err, special.ErrBulkCall) {
		t.Errorf("bad histogram: %v", err)
	}
	if _, _, err := CallArrayStats("nope", g, 0, true, []float64{1}); !errors.Is(err, special.ErrBulkCall) {
		t.Errorf("unknown function: %v", err)
	}
}
