//go:build cgo

package specialcgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_special_capi.a -ldl -lpthread -lm
#include "ricemath_special.h"
*/
import "C"

import (
	"fmt"
	"strings"

	special "github.com/ricemath/ricemath-special-rust/go"
)

// invoke keeps output and error storage private to this call. C retains neither pointer.
func invoke[T special.Float, V special.Float](f func(*V, *C.rm_special_error_detail) C.int32_t, names string) (T, error) {
	var out V
	var detail C.rm_special_error_detail
	code := f(&out, &detail)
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
		inputs := strings.Split(names, ",")
		if position >= 0 && position < len(inputs) {
			name = inputs[position]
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

// Gamma calls the Rust gamma function in float64 precision.
func Gamma(x float64) (float64, error) {
	return invoke[float64](func(out *C.double, detail *C.rm_special_error_detail) C.int32_t {
		return C.rm_special_gamma(C.double(x), out, detail)
	}, "x")
}

// GammaF32 calls the Rust gamma function in float32 precision.
func GammaF32(x float32) (float32, error) {
	return invoke[float32](func(out *C.float, detail *C.rm_special_error_detail) C.int32_t {
		return C.rm_special_gamma_f32(C.float(x), out, detail)
	}, "x")
}

// LnGamma calls the Rust ln_gamma function in float64 precision.
func LnGamma(x float64) (float64, error) {
	return invoke[float64](func(out *C.double, detail *C.rm_special_error_detail) C.int32_t {
		return C.rm_special_ln_gamma(C.double(x), out, detail)
	}, "x")
}

// LnGammaF32 calls the Rust ln_gamma function in float32 precision.
func LnGammaF32(x float32) (float32, error) {
	return invoke[float32](func(out *C.float, detail *C.rm_special_error_detail) C.int32_t {
		return C.rm_special_ln_gamma_f32(C.float(x), out, detail)
	}, "x")
}

// GammaSign calls the Rust gamma_sign function in float64 precision.
func GammaSign(x float64) (float64, error) {
	return invoke[float64](func(out *C.double, detail *C.rm_special_error_detail) C.int32_t {
		return C.rm_special_gamma_sign(C.double(x), out, detail)
	}, "x")
}

// GammaSignF32 calls the Rust gamma_sign function in float32 precision.
func GammaSignF32(x float32) (float32, error) {
	return invoke[float32](func(out *C.float, detail *C.rm_special_error_detail) C.int32_t {
		return C.rm_special_gamma_sign_f32(C.float(x), out, detail)
	}, "x")
}

// Digamma calls the Rust digamma function in float64 precision.
func Digamma(x float64) (float64, error) {
	return invoke[float64](func(out *C.double, detail *C.rm_special_error_detail) C.int32_t {
		return C.rm_special_digamma(C.double(x), out, detail)
	}, "x")
}

// DigammaF32 calls the Rust digamma function in float32 precision.
func DigammaF32(x float32) (float32, error) {
	return invoke[float32](func(out *C.float, detail *C.rm_special_error_detail) C.int32_t {
		return C.rm_special_digamma_f32(C.float(x), out, detail)
	}, "x")
}

// Trigamma calls the Rust trigamma function in float64 precision.
func Trigamma(x float64) (float64, error) {
	return invoke[float64](func(out *C.double, detail *C.rm_special_error_detail) C.int32_t {
		return C.rm_special_trigamma(C.double(x), out, detail)
	}, "x")
}

// TrigammaF32 calls the Rust trigamma function in float32 precision.
func TrigammaF32(x float32) (float32, error) {
	return invoke[float32](func(out *C.float, detail *C.rm_special_error_detail) C.int32_t {
		return C.rm_special_trigamma_f32(C.float(x), out, detail)
	}, "x")
}

// Erf calls the Rust erf function in float64 precision.
func Erf(x float64) (float64, error) {
	return invoke[float64](func(out *C.double, detail *C.rm_special_error_detail) C.int32_t {
		return C.rm_special_erf(C.double(x), out, detail)
	}, "x")
}

// ErfF32 calls the Rust erf function in float32 precision.
func ErfF32(x float32) (float32, error) {
	return invoke[float32](func(out *C.float, detail *C.rm_special_error_detail) C.int32_t {
		return C.rm_special_erf_f32(C.float(x), out, detail)
	}, "x")
}

// Erfc calls the Rust erfc function in float64 precision.
func Erfc(x float64) (float64, error) {
	return invoke[float64](func(out *C.double, detail *C.rm_special_error_detail) C.int32_t {
		return C.rm_special_erfc(C.double(x), out, detail)
	}, "x")
}

// ErfcF32 calls the Rust erfc function in float32 precision.
func ErfcF32(x float32) (float32, error) {
	return invoke[float32](func(out *C.float, detail *C.rm_special_error_detail) C.int32_t {
		return C.rm_special_erfc_f32(C.float(x), out, detail)
	}, "x")
}

// Erfcx calls the Rust erfcx function in float64 precision.
func Erfcx(x float64) (float64, error) {
	return invoke[float64](func(out *C.double, detail *C.rm_special_error_detail) C.int32_t {
		return C.rm_special_erfcx(C.double(x), out, detail)
	}, "x")
}

// ErfcxF32 calls the Rust erfcx function in float32 precision.
func ErfcxF32(x float32) (float32, error) {
	return invoke[float32](func(out *C.float, detail *C.rm_special_error_detail) C.int32_t {
		return C.rm_special_erfcx_f32(C.float(x), out, detail)
	}, "x")
}

// Dawson calls the Rust dawson function in float64 precision.
func Dawson(x float64) (float64, error) {
	return invoke[float64](func(out *C.double, detail *C.rm_special_error_detail) C.int32_t {
		return C.rm_special_dawson(C.double(x), out, detail)
	}, "x")
}

// DawsonF32 calls the Rust dawson function in float32 precision.
func DawsonF32(x float32) (float32, error) {
	return invoke[float32](func(out *C.float, detail *C.rm_special_error_detail) C.int32_t {
		return C.rm_special_dawson_f32(C.float(x), out, detail)
	}, "x")
}

// ErfInv calls the Rust erf_inv function in float64 precision.
func ErfInv(p float64) (float64, error) {
	return invoke[float64](func(out *C.double, detail *C.rm_special_error_detail) C.int32_t {
		return C.rm_special_erf_inv(C.double(p), out, detail)
	}, "p")
}

// ErfInvF32 calls the Rust erf_inv function in float32 precision.
func ErfInvF32(p float32) (float32, error) {
	return invoke[float32](func(out *C.float, detail *C.rm_special_error_detail) C.int32_t {
		return C.rm_special_erf_inv_f32(C.float(p), out, detail)
	}, "p")
}

// ErfcInv calls the Rust erfc_inv function in float64 precision.
func ErfcInv(q float64) (float64, error) {
	return invoke[float64](func(out *C.double, detail *C.rm_special_error_detail) C.int32_t {
		return C.rm_special_erfc_inv(C.double(q), out, detail)
	}, "q")
}

// ErfcInvF32 calls the Rust erfc_inv function in float32 precision.
func ErfcInvF32(q float32) (float32, error) {
	return invoke[float32](func(out *C.float, detail *C.rm_special_error_detail) C.int32_t {
		return C.rm_special_erfc_inv_f32(C.float(q), out, detail)
	}, "q")
}

// Beta calls the Rust beta function in float64 precision.
func Beta(a, b float64) (float64, error) {
	return invoke[float64](func(out *C.double, detail *C.rm_special_error_detail) C.int32_t {
		return C.rm_special_beta(C.double(a), C.double(b), out, detail)
	}, "a,b")
}

// BetaF32 calls the Rust beta function in float32 precision.
func BetaF32(a, b float32) (float32, error) {
	return invoke[float32](func(out *C.float, detail *C.rm_special_error_detail) C.int32_t {
		return C.rm_special_beta_f32(C.float(a), C.float(b), out, detail)
	}, "a,b")
}

// LnBeta calls the Rust ln_beta function in float64 precision.
func LnBeta(a, b float64) (float64, error) {
	return invoke[float64](func(out *C.double, detail *C.rm_special_error_detail) C.int32_t {
		return C.rm_special_ln_beta(C.double(a), C.double(b), out, detail)
	}, "a,b")
}

// LnBetaF32 calls the Rust ln_beta function in float32 precision.
func LnBetaF32(a, b float32) (float32, error) {
	return invoke[float32](func(out *C.float, detail *C.rm_special_error_detail) C.int32_t {
		return C.rm_special_ln_beta_f32(C.float(a), C.float(b), out, detail)
	}, "a,b")
}

// GammaRatio calls the Rust gamma_ratio function in float64 precision.
func GammaRatio(a, b float64) (float64, error) {
	return invoke[float64](func(out *C.double, detail *C.rm_special_error_detail) C.int32_t {
		return C.rm_special_gamma_ratio(C.double(a), C.double(b), out, detail)
	}, "a,b")
}

// GammaRatioF32 calls the Rust gamma_ratio function in float32 precision.
func GammaRatioF32(a, b float32) (float32, error) {
	return invoke[float32](func(out *C.float, detail *C.rm_special_error_detail) C.int32_t {
		return C.rm_special_gamma_ratio_f32(C.float(a), C.float(b), out, detail)
	}, "a,b")
}

// Pochhammer calls the Rust pochhammer function in float64 precision.
func Pochhammer(x, n float64) (float64, error) {
	return invoke[float64](func(out *C.double, detail *C.rm_special_error_detail) C.int32_t {
		return C.rm_special_pochhammer(C.double(x), C.double(n), out, detail)
	}, "x,n")
}

// PochhammerF32 calls the Rust pochhammer function in float32 precision.
func PochhammerF32(x, n float32) (float32, error) {
	return invoke[float32](func(out *C.float, detail *C.rm_special_error_detail) C.int32_t {
		return C.rm_special_pochhammer_f32(C.float(x), C.float(n), out, detail)
	}, "x,n")
}

// GammaP calls the Rust gamma_p function in float64 precision.
func GammaP(a, x float64) (float64, error) {
	return invoke[float64](func(out *C.double, detail *C.rm_special_error_detail) C.int32_t {
		return C.rm_special_gamma_p(C.double(a), C.double(x), out, detail)
	}, "a,x")
}

// GammaPF32 calls the Rust gamma_p function in float32 precision.
func GammaPF32(a, x float32) (float32, error) {
	return invoke[float32](func(out *C.float, detail *C.rm_special_error_detail) C.int32_t {
		return C.rm_special_gamma_p_f32(C.float(a), C.float(x), out, detail)
	}, "a,x")
}

// GammaQ calls the Rust gamma_q function in float64 precision.
func GammaQ(a, x float64) (float64, error) {
	return invoke[float64](func(out *C.double, detail *C.rm_special_error_detail) C.int32_t {
		return C.rm_special_gamma_q(C.double(a), C.double(x), out, detail)
	}, "a,x")
}

// GammaQF32 calls the Rust gamma_q function in float32 precision.
func GammaQF32(a, x float32) (float32, error) {
	return invoke[float32](func(out *C.float, detail *C.rm_special_error_detail) C.int32_t {
		return C.rm_special_gamma_q_f32(C.float(a), C.float(x), out, detail)
	}, "a,x")
}

// GammaPInv calls the Rust gamma_p_inv function in float64 precision.
func GammaPInv(a, p float64) (float64, error) {
	return invoke[float64](func(out *C.double, detail *C.rm_special_error_detail) C.int32_t {
		return C.rm_special_gamma_p_inv(C.double(a), C.double(p), out, detail)
	}, "a,p")
}

// GammaPInvF32 calls the Rust gamma_p_inv function in float32 precision.
func GammaPInvF32(a, p float32) (float32, error) {
	return invoke[float32](func(out *C.float, detail *C.rm_special_error_detail) C.int32_t {
		return C.rm_special_gamma_p_inv_f32(C.float(a), C.float(p), out, detail)
	}, "a,p")
}

// GammaQInv calls the Rust gamma_q_inv function in float64 precision.
func GammaQInv(a, q float64) (float64, error) {
	return invoke[float64](func(out *C.double, detail *C.rm_special_error_detail) C.int32_t {
		return C.rm_special_gamma_q_inv(C.double(a), C.double(q), out, detail)
	}, "a,q")
}

// GammaQInvF32 calls the Rust gamma_q_inv function in float32 precision.
func GammaQInvF32(a, q float32) (float32, error) {
	return invoke[float32](func(out *C.float, detail *C.rm_special_error_detail) C.int32_t {
		return C.rm_special_gamma_q_inv_f32(C.float(a), C.float(q), out, detail)
	}, "a,q")
}

// BetaInc calls the Rust beta_inc function in float64 precision.
func BetaInc(a, b, x float64) (float64, error) {
	return invoke[float64](func(out *C.double, detail *C.rm_special_error_detail) C.int32_t {
		return C.rm_special_beta_inc(C.double(a), C.double(b), C.double(x), out, detail)
	}, "a,b,x")
}

// BetaIncF32 calls the Rust beta_inc function in float32 precision.
func BetaIncF32(a, b, x float32) (float32, error) {
	return invoke[float32](func(out *C.float, detail *C.rm_special_error_detail) C.int32_t {
		return C.rm_special_beta_inc_f32(C.float(a), C.float(b), C.float(x), out, detail)
	}, "a,b,x")
}

// BetaIncInv calls the Rust beta_inc_inv function in float64 precision.
func BetaIncInv(a, b, p float64) (float64, error) {
	return invoke[float64](func(out *C.double, detail *C.rm_special_error_detail) C.int32_t {
		return C.rm_special_beta_inc_inv(C.double(a), C.double(b), C.double(p), out, detail)
	}, "a,b,p")
}

// BetaIncInvF32 calls the Rust beta_inc_inv function in float32 precision.
func BetaIncInvF32(a, b, p float32) (float32, error) {
	return invoke[float32](func(out *C.float, detail *C.rm_special_error_detail) C.int32_t {
		return C.rm_special_beta_inc_inv_f32(C.float(a), C.float(b), C.float(p), out, detail)
	}, "a,b,p")
}
