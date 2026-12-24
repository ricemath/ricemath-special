package special

// Method constants of airy.go: the same values as src/airy_consts.rs, which tools/oracle/gen_airy.py writes.
// TestAiryConstantsMatchRust compares them with that file. Do not edit by hand.
var (
	airyAI0    = dd{0.355_028_053_887_817_2, 2.052_336_324_362_12e-17}
	airyAIP0   = dd{0.258_819_403_792_806_8, -2.522_243_111_610_832e-17}
	airyPiLow  = 1.224_646_799_147_353_2e-16
	_airyGuard = struct{}{}
)
