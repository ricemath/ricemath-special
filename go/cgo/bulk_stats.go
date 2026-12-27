//go:build cgo && ricemath_capi

package specialcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_special_capi.a -ldl -lpthread -lm
#include <stdlib.h>
#include "ricemath_special.h"

// The statistics structure and its arrays are in C memory, so no Go pointer holds a Go pointer.
static int32_t batch_stats(int32_t id, size_t rows, uint64_t first_row, size_t n_inputs, const double *a, const double *b, double *out, int32_t *status, rm_special_bulk_stats *stats) {
    const double *inputs[2] = {a, b};
    return rm_special_call_batch_stats(id, rows, first_row, n_inputs, inputs, out, status, stats);
}
*/
import "C"

import (
	"errors"
	"math"
	"runtime"
	"unsafe"

	special "ricemath.com/special"
)

const (
	maxLimits = 16
	maxBins   = 256
)

// SummaryValues is the summary of some results. With Count 0 the mean, deviation, smallest and
// largest are NaN.
type SummaryValues struct {
	Count, Failed uint64
	Mean, StdDev  float64
	MinRow        uint64
	Min           float64
	MaxRow        uint64
	Max           float64
}

// LimitCounts is the number of rows below a limit and at or above it.
type LimitCounts struct {
	Limit            float64
	Below, AtOrAbove uint64
}

// HistogramValues has the bin counts between Low and High; Below and Above count the rows outside.
type HistogramValues struct {
	Low, High    float64
	Counts       []uint64
	Below, Above uint64
}

// StatsOptions says which statistics a bulk call counts. The zero value asks for nothing.
type StatsOptions struct {
	Summary  bool      // the summary of all rows
	Limits   []float64 // up to 16 limits
	Bins     int       // 1 to 256 histogram bins between HistLow and HistHigh; 0 for no histogram
	HistLow  float64
	HistHigh float64
	Groups   []uint32 // one group number for each row of the whole file
}

// Statistics holds the statistics of a bulk call. The C library calculates every number. Pass the
// same value to a later CallArrayStats call to continue over chunks, and join the values of several
// threads with Merge. The named fields are filled after each call. Close frees the C memory.
type Statistics struct {
	Summary   *SummaryValues
	Limits    []LimitCounts
	Histogram *HistogramValues
	Groups    []SummaryValues

	c       *C.rm_special_bulk_stats
	groups  int
	bins    int
	limits  int
	summary bool
}

// NewStatistics makes empty statistics with the parts that options asks for.
func NewStatistics(o StatsOptions) (*Statistics, error) {
	if len(o.Limits) > maxLimits {
		return nil, errors.Join(special.ErrBulkCall, errors.New("at most 16 limits"))
	}
	if o.Bins != 0 && (o.Bins < 1 || o.Bins > maxBins || !(o.HistLow < o.HistHigh)) {
		return nil, errors.Join(special.ErrBulkCall, errors.New("histogram needs low < high and 1 to 256 bins"))
	}
	s := &Statistics{limits: len(o.Limits), bins: o.Bins, summary: o.Summary}
	for _, g := range o.Groups {
		s.groups = max(s.groups, int(g)+1)
	}
	c := (*C.rm_special_bulk_stats)(C.calloc(1, C.size_t(unsafe.Sizeof(C.rm_special_bulk_stats{}))))
	s.c = c
	c.size = C.size_t(unsafe.Sizeof(*c))
	if o.Summary {
		c.summary = (*C.rm_special_summary)(C.calloc(1, C.size_t(unsafe.Sizeof(C.rm_special_summary{}))))
		C.rm_special_summary_init(c.summary, 1)
	}
	if n := len(o.Limits); n > 0 {
		c.n_limits = C.size_t(n)
		c.limits = (*C.rm_special_limit)(C.calloc(C.size_t(n), C.size_t(unsafe.Sizeof(C.rm_special_limit{}))))
		for i, v := range o.Limits {
			slice(c.limits, n)[i].limit = C.double(v)
		}
	}
	if o.Bins > 0 {
		c.n_bins, c.hist_low, c.hist_high = C.size_t(o.Bins), C.double(o.HistLow), C.double(o.HistHigh)
		c.bin_counts = (*C.uint64_t)(C.calloc(C.size_t(o.Bins), 8))
	}
	if s.groups > 0 {
		c.n_groups = C.size_t(s.groups)
		c.groups = (*C.rm_special_summary)(C.calloc(C.size_t(s.groups), C.size_t(unsafe.Sizeof(C.rm_special_summary{}))))
		C.rm_special_summary_init(c.groups, C.size_t(s.groups))
		c.n_group_ids = C.size_t(len(o.Groups))
		c.group_ids = (*C.uint32_t)(C.calloc(C.size_t(len(o.Groups)), 4))
		copy(unsafe.Slice((*uint32)(unsafe.Pointer(c.group_ids)), len(o.Groups)), o.Groups)
	}
	runtime.SetFinalizer(s, (*Statistics).Close)
	s.refresh()
	return s, nil
}

func slice[T any](p *T, n int) []T { return unsafe.Slice(p, n) }

// Close frees the C memory. It is safe to call it more than once.
func (s *Statistics) Close() {
	if s.c == nil {
		return
	}
	c := s.c
	for _, p := range []unsafe.Pointer{
		unsafe.Pointer(c.summary), unsafe.Pointer(c.limits), unsafe.Pointer(c.bin_counts),
		unsafe.Pointer(c.groups), unsafe.Pointer(c.group_ids), unsafe.Pointer(c),
	} {
		C.free(p)
	}
	s.c = nil
	runtime.SetFinalizer(s, nil)
}

func readSummary(p *C.rm_special_summary) SummaryValues {
	var v C.rm_special_summary_values
	C.rm_special_summary_values_get(p, &v)
	return SummaryValues{
		uint64(v.count), uint64(v.failed), float64(v.mean), float64(v.std_dev),
		uint64(v.min_row), float64(v.min), uint64(v.max_row), float64(v.max),
	}
}

// refresh copies the numbers of the C library into the named fields.
func (s *Statistics) refresh() {
	c := s.c
	if s.summary {
		v := readSummary(c.summary)
		s.Summary = &v
	}
	s.Limits = s.Limits[:0]
	if s.limits > 0 {
		for _, l := range slice(c.limits, s.limits) {
			s.Limits = append(s.Limits, LimitCounts{float64(l.limit), uint64(l.below), uint64(l.at_or_above)})
		}
	}
	if s.bins > 0 {
		counts := make([]uint64, s.bins)
		for i, v := range slice(c.bin_counts, s.bins) {
			counts[i] = uint64(v)
		}
		s.Histogram = &HistogramValues{float64(c.hist_low), float64(c.hist_high), counts, uint64(c.hist_below), uint64(c.hist_above)}
	}
	s.Groups = s.Groups[:0]
	for i := 0; i < s.groups; i++ {
		s.Groups = append(s.Groups, readSummary((*C.rm_special_summary)(unsafe.Add(unsafe.Pointer(c.groups), i*int(unsafe.Sizeof(C.rm_special_summary{}))))))
	}
}

// Merge adds the counts of other to s with the C library; both need the same parts, limits and
// edges. The error wraps special.ErrBulkCall.
func (s *Statistics) Merge(other *Statistics) error {
	if s == other || s.c == nil || other == nil || other.c == nil || C.rm_special_bulk_stats_merge(s.c, other.c) != 0 {
		return errors.Join(special.ErrBulkCall, errors.New("the statistics have different parts and cannot be merged"))
	}
	s.refresh()
	return nil
}

// CallArrayStats is the second bulk call: CallArray with statistics. The C library calls the
// function for every row and counts the results into stats, in one call. firstRow is the number of
// the first row of this call in the whole file. With values false the value slice is empty (only
// the statistics are wanted). The plain CallArray does not change.
func CallArrayStats(name string, stats *Statistics, firstRow uint64, values bool, columns ...[]float64) (value []float64, status []int32, err error) {
	if stats == nil || stats.c == nil {
		return nil, nil, errors.Join(special.ErrBulkCall, errors.New("statistics are nil or closed"))
	}
	if len(columns) < 1 || len(columns) > 2 {
		return nil, nil, errors.Join(special.ErrBulkCall, errors.New("wrong number of columns"))
	}
	rows := 1
	for _, c := range columns {
		if len(c) != 1 {
			rows = len(c)
		}
	}
	wide := [][]float64{make([]float64, rows), make([]float64, rows)}
	for k, c := range columns {
		if len(c) != 1 && len(c) != rows {
			return nil, nil, errors.Join(special.ErrBulkCall, errors.New("columns of other lengths"))
		}
		for i := range wide[k] {
			wide[k][i] = c[min(i, len(c)-1)]
		}
	}
	cname := C.CString(name)
	defer C.free(unsafe.Pointer(cname))
	var id C.int32_t
	if C.rm_special_function_id(cname, &id) != 0 || int(C.rm_special_function_arity(id)) != len(columns) {
		return nil, nil, errors.Join(special.ErrBulkCall, errors.New("unknown function or wrong number of columns"))
	}
	n := 0
	if values {
		n = rows
	}
	value = make([]float64, n)
	status = make([]int32, rows)
	if rows == 0 {
		return value, status, nil
	}
	var out *C.double
	if values {
		out = (*C.double)(&value[0])
	}
	if C.batch_stats(id, C.size_t(rows), C.uint64_t(firstRow), C.size_t(len(columns)), (*C.double)(&wide[0][0]),
		(*C.double)(&wide[1][0]), out, (*C.int32_t)(&status[0]), stats.c) != 0 {
		return nil, nil, errors.Join(special.ErrBulkCall, errors.New("c library refused the call"))
	}
	for i := 0; values && i < rows; i++ {
		if status[i] != 0 {
			value[i] = math.NaN()
		}
	}
	stats.refresh()
	return value, status, nil
}
