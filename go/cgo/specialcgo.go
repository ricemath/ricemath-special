//go:build cgo && ricemath_capi

package specialcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_special_capi.a -ldl -lpthread -lm
#include <stdlib.h>
#include "ricemath_special.h"

// Widen f32 results exactly after computing through the f32 C entry point.
#define CALL(ID, NAME, ...) case ID: { \
    if (narrow) { float value = 0; int32_t code = rm_special_##NAME##_f32(__VA_ARGS__, &value, detail); *out = value; return code; } \
    return rm_special_##NAME(__VA_ARGS__, out, detail); }
static int32_t call(int id, int narrow, double a, double b, double c, double *out, rm_special_error_detail *detail) {
    switch (id) {
    CALL(0, gamma, a)
    CALL(1, ln_gamma, a)
    CALL(2, gamma_sign, a)
    CALL(3, digamma, a)
    CALL(4, trigamma, a)
    CALL(5, erf, a)
    CALL(6, erfc, a)
    CALL(7, erfcx, a)
    CALL(8, dawson, a)
    CALL(9, erf_inv, a)
    CALL(10, erfc_inv, a)
    CALL(11, beta, a, b)
    CALL(12, ln_beta, a, b)
    CALL(13, gamma_ratio, a, b)
    CALL(14, pochhammer, a, b)
    CALL(15, gamma_p, a, b)
    CALL(16, gamma_q, a, b)
    CALL(17, gamma_p_inv, a, b)
    CALL(18, gamma_q_inv, a, b)
    CALL(19, beta_inc, a, b, c)
    CALL(20, beta_inc_inv, a, b, c)
    default: return RM_SPECIAL_UNKNOWN_ERROR;
    }
}
#undef CALL

// One call of the C library for the whole column. The column pointers go into a C array here, so no Go pointer holds a Go pointer.
static int32_t batch(int32_t id, size_t rows, size_t n_inputs, const double *a, const double *b, double *out, int32_t *status) {
    const double *inputs[2] = {a, b};
    double *outputs[1] = {out};
    return rm_special_call_batch(id, rows, n_inputs, inputs, 1, outputs, status);
}
*/
import "C"

import (
	"errors"
	"fmt"
	"math"
	"unsafe"

	special "ricemath.com/special"
)

// call keeps output and error storage private to this call; C retains no pointers.
func call[T special.Float](id int, names string, a, b, c T) (T, error) {
	narrow := 0
	if T(1)+T(0x1p-24) == T(1) {
		narrow = 1
	}
	var out C.double
	var detail C.rm_special_error_detail
	code := C.call(C.int(id), C.int(narrow), C.double(a), C.double(b), C.double(c), &out, &detail)
	return T(out), statusError(code, &detail, names)
}

func statusError(code C.int32_t, detail *C.rm_special_error_detail, names string) error {
	if code == C.RM_SPECIAL_OK {
		return nil
	}
	reason := C.GoString(&detail.reason[0])
	switch C.rm_special_error_kind(code) {
	case C.RM_SPECIAL_INVALID_INPUT:
		name := C.GoString(&detail.field[0])
		position := int(code)/256 - 1
		if position >= 0 && 2*position < len(names) {
			name = string(names[2*position])
		}
		return &special.InvalidInputError{Name: name, Reason: reason}
	case C.RM_SPECIAL_NO_VALUE:
		return &special.NoValueError{Reason: reason}
	case C.RM_SPECIAL_NO_CONVERGENCE:
		return &special.NoConvergenceError{Reason: reason}
	default:
		return fmt.Errorf("specialcgo: C status %s (%d): %s", C.GoString(C.rm_special_error_kind_name(code)), code, reason)
	}
}

// Gamma calls Rust gamma in float64 precision.
func Gamma(x float64) (float64, error) { return call(0, "x", x, 0, 0) }

// GammaF32 calls Rust gamma in float32 precision.
func GammaF32(x float32) (float32, error) { return call(0, "x", x, 0, 0) }

// LnGamma calls Rust ln_gamma in float64 precision.
func LnGamma(x float64) (float64, error) { return call(1, "x", x, 0, 0) }

// LnGammaF32 calls Rust ln_gamma in float32 precision.
func LnGammaF32(x float32) (float32, error) { return call(1, "x", x, 0, 0) }

// GammaSign calls Rust gamma_sign in float64 precision.
func GammaSign(x float64) (float64, error) { return call(2, "x", x, 0, 0) }

// GammaSignF32 calls Rust gamma_sign in float32 precision.
func GammaSignF32(x float32) (float32, error) { return call(2, "x", x, 0, 0) }

// Digamma calls Rust digamma in float64 precision.
func Digamma(x float64) (float64, error) { return call(3, "x", x, 0, 0) }

// DigammaF32 calls Rust digamma in float32 precision.
func DigammaF32(x float32) (float32, error) { return call(3, "x", x, 0, 0) }

// Trigamma calls Rust trigamma in float64 precision.
func Trigamma(x float64) (float64, error) { return call(4, "x", x, 0, 0) }

// TrigammaF32 calls Rust trigamma in float32 precision.
func TrigammaF32(x float32) (float32, error) { return call(4, "x", x, 0, 0) }

// Erf calls Rust erf in float64 precision.
func Erf(x float64) (float64, error) { return call(5, "x", x, 0, 0) }

// ErfF32 calls Rust erf in float32 precision.
func ErfF32(x float32) (float32, error) { return call(5, "x", x, 0, 0) }

// Erfc calls Rust erfc in float64 precision.
func Erfc(x float64) (float64, error) { return call(6, "x", x, 0, 0) }

// ErfcF32 calls Rust erfc in float32 precision.
func ErfcF32(x float32) (float32, error) { return call(6, "x", x, 0, 0) }

// Erfcx calls Rust erfcx in float64 precision.
func Erfcx(x float64) (float64, error) { return call(7, "x", x, 0, 0) }

// ErfcxF32 calls Rust erfcx in float32 precision.
func ErfcxF32(x float32) (float32, error) { return call(7, "x", x, 0, 0) }

// Dawson calls Rust dawson in float64 precision.
func Dawson(x float64) (float64, error) { return call(8, "x", x, 0, 0) }

// DawsonF32 calls Rust dawson in float32 precision.
func DawsonF32(x float32) (float32, error) { return call(8, "x", x, 0, 0) }

// ErfInv calls Rust erf_inv in float64 precision.
func ErfInv(p float64) (float64, error) { return call(9, "p", p, 0, 0) }

// ErfInvF32 calls Rust erf_inv in float32 precision.
func ErfInvF32(p float32) (float32, error) { return call(9, "p", p, 0, 0) }

// ErfcInv calls Rust erfc_inv in float64 precision.
func ErfcInv(q float64) (float64, error) { return call(10, "q", q, 0, 0) }

// ErfcInvF32 calls Rust erfc_inv in float32 precision.
func ErfcInvF32(q float32) (float32, error) { return call(10, "q", q, 0, 0) }

// Beta calls Rust beta in float64 precision.
func Beta(a, b float64) (float64, error) { return call(11, "a,b", a, b, 0) }

// BetaF32 calls Rust beta in float32 precision.
func BetaF32(a, b float32) (float32, error) { return call(11, "a,b", a, b, 0) }

// LnBeta calls Rust ln_beta in float64 precision.
func LnBeta(a, b float64) (float64, error) { return call(12, "a,b", a, b, 0) }

// LnBetaF32 calls Rust ln_beta in float32 precision.
func LnBetaF32(a, b float32) (float32, error) { return call(12, "a,b", a, b, 0) }

// GammaRatio calls Rust gamma_ratio in float64 precision.
func GammaRatio(a, b float64) (float64, error) { return call(13, "a,b", a, b, 0) }

// GammaRatioF32 calls Rust gamma_ratio in float32 precision.
func GammaRatioF32(a, b float32) (float32, error) { return call(13, "a,b", a, b, 0) }

// Pochhammer calls Rust pochhammer in float64 precision.
func Pochhammer(x, n float64) (float64, error) { return call(14, "x,n", x, n, 0) }

// PochhammerF32 calls Rust pochhammer in float32 precision.
func PochhammerF32(x, n float32) (float32, error) { return call(14, "x,n", x, n, 0) }

// GammaP calls Rust gamma_p in float64 precision.
func GammaP(a, x float64) (float64, error) { return call(15, "a,x", a, x, 0) }

// GammaPF32 calls Rust gamma_p in float32 precision.
func GammaPF32(a, x float32) (float32, error) { return call(15, "a,x", a, x, 0) }

// GammaQ calls Rust gamma_q in float64 precision.
func GammaQ(a, x float64) (float64, error) { return call(16, "a,x", a, x, 0) }

// GammaQF32 calls Rust gamma_q in float32 precision.
func GammaQF32(a, x float32) (float32, error) { return call(16, "a,x", a, x, 0) }

// GammaPInv calls Rust gamma_p_inv in float64 precision.
func GammaPInv(a, p float64) (float64, error) { return call(17, "a,p", a, p, 0) }

// GammaPInvF32 calls Rust gamma_p_inv in float32 precision.
func GammaPInvF32(a, p float32) (float32, error) { return call(17, "a,p", a, p, 0) }

// GammaQInv calls Rust gamma_q_inv in float64 precision.
func GammaQInv(a, q float64) (float64, error) { return call(18, "a,q", a, q, 0) }

// GammaQInvF32 calls Rust gamma_q_inv in float32 precision.
func GammaQInvF32(a, q float32) (float32, error) { return call(18, "a,q", a, q, 0) }

// BetaInc calls Rust beta_inc in float64 precision.
func BetaInc(a, b, x float64) (float64, error) { return call(19, "a,b,x", a, b, x) }

// BetaIncF32 calls Rust beta_inc in float32 precision.
func BetaIncF32(a, b, x float32) (float32, error) { return call(19, "a,b,x", a, b, x) }

// BetaIncInv calls Rust beta_inc_inv in float64 precision.
func BetaIncInv(a, b, p float64) (float64, error) { return call(20, "a,b,p", a, b, p) }

// BetaIncInvF32 calls Rust beta_inc_inv in float32 precision.
func BetaIncInvF32(a, b, p float32) (float32, error) { return call(20, "a,b,p", a, b, p) }

// CallArray calls the C library once for a whole column. Columns, the length 1 rule, the result and
// the status codes are those of special.CallArray; the C library does the loop. A bad row has NaN
// and a status that is not 0.
func CallArray(name string, columns ...[]float64) (value []float64, status []int32, err error) {
	if len(columns) < 1 || len(columns) > 2 {
		return nil, nil, errors.Join(special.ErrBulkCall, errors.New("wrong number of columns"))
	}
	rows := 1
	for _, c := range columns {
		if len(c) != 1 {
			rows = len(c)
		}
	}
	// The second column is zeros for a function of one input: C reads only the columns it needs.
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
	if C.rm_special_function_id(cname, &id) != 0 {
		return nil, nil, errors.Join(special.ErrBulkCall, errors.New("unknown function "+name))
	}
	if int(C.rm_special_function_arity(id)) != len(columns) {
		return nil, nil, errors.Join(special.ErrBulkCall, errors.New("wrong number of columns"))
	}
	value = make([]float64, rows)
	status = make([]int32, rows)
	if rows == 0 {
		return value, status, nil
	}
	if C.batch(id, C.size_t(rows), C.size_t(len(columns)), (*C.double)(&wide[0][0]), (*C.double)(&wide[1][0]),
		(*C.double)(&value[0]), (*C.int32_t)(&status[0])) != 0 {
		return nil, nil, errors.Join(special.ErrBulkCall, errors.New("c library refused the call"))
	}
	for i, code := range status {
		if code != 0 {
			value[i] = math.NaN()
		}
	}
	return value, status, nil
}

// FunctionCount returns the number of functions in the C bulk catalogue.
func FunctionCount() int { return int(C.rm_special_function_count()) }

// FunctionName returns the C name for an id from zero through FunctionCount()-1.
// An invalid id returns ErrBulkCall.
func FunctionName(function int) (string, error) {
	if function < 0 || function >= FunctionCount() {
		return "", errors.Join(special.ErrBulkCall, errors.New("unknown function id"))
	}
	for capacity := 64; ; capacity *= 2 {
		buffer := make([]C.char, capacity)
		if C.rm_special_function_name(C.int32_t(function), &buffer[0], C.size_t(capacity)) == C.RM_SPECIAL_OK {
			return C.GoString(&buffer[0]), nil
		}
	}
}
