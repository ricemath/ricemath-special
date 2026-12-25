function [y, err] = ln_hyp1f1(a, b, x)
%LN_HYP1F1 Special function ln_hyp1f1 (group: out points to two values: ln |M|, sign of M), element by element.
%   Y = ricemath.special.ln_hyp1f1(a, b, x) calls the ricemath special C library.
%
%   Inputs (real arrays, dimensionless; scalars broadcast, other sizes must agree):
%     a  real numeric array
%     b  real numeric array
%     x  real numeric array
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

    [y, err] = ricemath_special_call('ln_hyp1f1', nargout, a, b, x);
end
