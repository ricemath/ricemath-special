/* List functions: they return an array, so Excel spills it. Kinds:
 * airy  - one input x; one row of 4 cells: Ai(x), Ai'(x), Bi(x), Bi'(x) (scaled forms for airy_scaled).
 * zeros - one input len (a whole number, 1 to LIST_CAPACITY); one column of len zeros.
 * fill  - inputs x and len; one column of len values, the orders 0 to len-1.
 * The first inclusion is from xll_abi.h: declare each kind there. */
#ifndef RICEMATH_UDF_LIST_KINDS
#define RICEMATH_UDF_LIST_KINDS
#define LIST_CAPACITY 4096
#define PARAMS_airy double a
#define PARAMS_zeros double a
#define PARAMS_fill double a, double b
#define PARAMS_pair PARAMS_fill
#define PARAMS_order_zeros PARAMS_fill
#define PASS_airy a
#define PASS_zeros a
#define PASS_fill a, b
#define PASS_pair PASS_fill
#define PASS_order_zeros PASS_fill
#define TYPE_airy "QB$"
#define TYPE_zeros "QB$"
#define TYPE_fill "QBB$"
#define TYPE_pair TYPE_fill
#define TYPE_order_zeros TYPE_fill
#define NAMES_airy "x"
#define NAMES_zeros "len"
#define NAMES_fill "x,len"
#define NAMES_pair "nu,x"
#define NAMES_order_zeros "n,len"
#define ARITY_airy 1
#define ARITY_zeros 1
#define ARITY_fill 2
#define ARITY_pair 2
#define ARITY_order_zeros 2
#undef LIST
#define LIST(name, id, kind, help) __declspec(dllexport) XLOPER12 *WINAPI xll_##name(PARAMS_##kind);
#endif
/* C name, Excel id, kind, function help (dimensionless units). */
LIST(airy, AIRY, airy, "Airy functions Ai, Ai', Bi, Bi' at x as one row of 4 cells. Dimensionless arguments and result.")
LIST(airy_scaled, AIRY_SCALED, airy, "Exponentially scaled Airy functions Ai, Ai', Bi, Bi' at x as one row of 4 cells. Dimensionless arguments and result.")
LIST(airy_ai_zeros, AIRY_AI_ZEROS, zeros, "First len zeros of Ai as one column (len from 1 to 4096). Dimensionless arguments and result.")
LIST(airy_aip_zeros, AIRY_AIP_ZEROS, zeros, "First len zeros of Ai' as one column (len from 1 to 4096). Dimensionless arguments and result.")
LIST(airy_bi_zeros, AIRY_BI_ZEROS, zeros, "First len zeros of Bi as one column (len from 1 to 4096). Dimensionless arguments and result.")
LIST(airy_bip_zeros, AIRY_BIP_ZEROS, zeros, "First len zeros of Bi' as one column (len from 1 to 4096). Dimensionless arguments and result.")
LIST(bessel_j_fill, BESSEL_J_FILL, fill, "Bessel function J of the orders 0 to len-1 at x as one column (len from 1 to 4096). Dimensionless arguments and result.")
LIST(bessel_y_fill, BESSEL_Y_FILL, fill, "Bessel function Y of the orders 0 to len-1 at x as one column (len from 1 to 4096). Dimensionless arguments and result.")
LIST(bessel_i_fill, BESSEL_I_FILL, fill, "Modified Bessel function I of the orders 0 to len-1 at x as one column (len from 1 to 4096). Dimensionless arguments and result.")
LIST(bessel_ie_fill, BESSEL_IE_FILL, fill, "Exponentially scaled modified Bessel function I of the orders 0 to len-1 at x as one column (len from 1 to 4096). Dimensionless arguments and result.")
LIST(bessel_k_fill, BESSEL_K_FILL, fill, "Modified Bessel function K of the orders 0 to len-1 at x as one column (len from 1 to 4096). Dimensionless arguments and result.")
LIST(bessel_ke_fill, BESSEL_KE_FILL, fill, "Exponentially scaled modified Bessel function K of the orders 0 to len-1 at x as one column (len from 1 to 4096). Dimensionless arguments and result.")
LIST(bessel_jy_nu, BESSEL_JY_NU, pair, "Bessel J and Y of real order nu at x as one row of 2 cells. Dimensionless arguments and result.")
LIST(bessel_ik_nu, BESSEL_IK_NU, pair, "Modified Bessel I and K of real order nu at x as one row of 2 cells. Dimensionless arguments and result.")
LIST(bessel_j_zeros, BESSEL_J_ZEROS, order_zeros, "First len positive zeros of J of unsigned integer order n as one column (len from 1 to 4096). Dimensionless arguments and result.")
