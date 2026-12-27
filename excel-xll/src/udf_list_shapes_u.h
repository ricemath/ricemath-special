/* Shapes of the measured (_U) functions: the inputs of the plain shape, then one deviation for each. */
#ifndef RICEMATH_UDFU_SHAPES
#define RICEMATH_UDFU_SHAPES
#define PARAMS_unary_u double a, double sa
#define PARAMS_binary_u double a, double b, double sa, double sb
#define PARAMS_ternary_u double a, double b, double c, double sa, double sb, double sc
#define PARAMS_order_u double n, double x, double sn, double sx
#define PASS_unary_u a, sa
#define PASS_binary_u a, b, sa, sb
#define PASS_ternary_u a, b, c, sa, sb, sc
#define PASS_order_u n, x, sn, sx
#define TYPE_unary_u "QBB$"
#define TYPE_binary_u "QBBBB$"
#define TYPE_ternary_u "QBBBBBB$"
#define TYPE_order_u "QBBBB$"
#define NAMES_unary_u "x,x_sd"
#define NAMES_binary_u "a,b,a_sd,b_sd"
#define NAMES_ternary_u "a,b,c,a_sd,b_sd,c_sd"
#define NAMES_order_u "n,x,n_sd,x_sd"
/* Number of inputs (deviations follow them) and number of cells of the argument list. */
#define INPUTS_unary_u 1
#define INPUTS_binary_u 2
#define INPUTS_ternary_u 3
#define INPUTS_order_u 2
#define PARAMS_real_order_u PARAMS_order_u
#define PASS_real_order_u PASS_order_u
#define TYPE_real_order_u TYPE_order_u
#define NAMES_real_order_u "nu,x,nu_sd,x_sd"
#define INPUTS_real_order_u 2
#define SD_HELP "Standard deviation of the input of the same position, in its unit; an empty cell counts as 0."
#define U_HELP_TAIL " Takes one standard deviation for each input; returns one row: value, std_dev, note."
#endif
