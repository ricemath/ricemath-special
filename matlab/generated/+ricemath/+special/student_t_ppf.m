function [y, err] = student_t_ppf(p, df)
%STUDENT_T_PPF Special function student_t_ppf (group: distribution functions), element by element.
%   Y = ricemath.special.student_t_ppf(p, df) calls the ricemath special C library.
%
%   Inputs (real arrays, dimensionless; scalars broadcast, other sizes must agree):
%     p  real numeric array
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

    [y, err] = ricemath_special_call('student_t_ppf', nargout, p, df);
end
