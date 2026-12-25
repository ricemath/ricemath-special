package special

import (
	"math"
	"testing"
)

// Go math.Log is wrong for subnormal arguments; LambertWm1 must still satisfy w + ln(-w) = ln(-x).
func TestLambertWm1Subnormal(t *testing.T) {
	w, err := LambertWm1(-5e-324)
	require(t, err == nil && math.Abs(w+751.0615595398791) <= 1e-9, w, err)
}
