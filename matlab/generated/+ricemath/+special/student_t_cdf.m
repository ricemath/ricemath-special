function y = student_t_cdf(df, t)
%STUDENT_T_CDF Special function student_t_cdf (group: inverse incomplete beta), element by element.
%   Y = ricemath.special.student_t_cdf(df, t) calls the ricemath special C library.
%
%   Inputs (real arrays, dimensionless; scalars broadcast, other sizes must agree):
%     df  real numeric array
%     t  real numeric array
%
%   Outputs:
%     y  array of the input shape; double, or single when any input is single.
%
%   Errors:
%     ricemath:special:<kind name>  with the error detail text of the C library
%     (invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error).
%
% Copyright (c) 2026 Kevin J. Rice

    y = ricemath_special_call('student_t_cdf', df, t);
end
