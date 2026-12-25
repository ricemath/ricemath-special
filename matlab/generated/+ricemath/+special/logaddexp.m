function [y, err] = logaddexp(a, b)
%LOGADDEXP Special function logaddexp (group: stable helpers), element by element.
%   Y = ricemath.special.logaddexp(a, b) calls the ricemath special C library.
%
%   Inputs (real arrays, dimensionless; scalars broadcast, other sizes must agree):
%     a  real numeric array
%     b  real numeric array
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

    [y, err] = ricemath_special_call('logaddexp', nargout, a, b);
end
