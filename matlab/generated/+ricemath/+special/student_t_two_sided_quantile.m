function [y, err] = student_t_two_sided_quantile(confidence, df)
%STUDENT_T_TWO_SIDED_QUANTILE Special function student_t_two_sided_quantile (group: distribution functions), element by element.
%   Y = ricemath.special.student_t_two_sided_quantile(confidence, df) calls the ricemath special C library.
%
%   Inputs (real arrays, dimensionless; scalars broadcast, other sizes must agree):
%     confidence  real numeric array
%     df  real numeric array
%
%   Outputs:
%     y  array of the input shape; double, or single when any input is single.
%     err  empty on success; C status and detail on failure (y is empty).
%
%   Errors:
%     ricemath:special:<kind name>  with the error detail text of the C library
%     (invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error).
%
% Copyright (c) 2026 Kevin J. Rice

    [y, err] = ricemath_special_call('student_t_two_sided_quantile', nargout, confidence, df);
end
