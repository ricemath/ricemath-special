package special

import "testing"

// Given oracle inverse rows, when replayed, then both float types meet O, X and P bounds.
func TestGammaPInvAndGammaQInvReplay(t *testing.T) {
	gammaReplay[float64](t, true)
	gammaReplay[float32](t, true)
}
