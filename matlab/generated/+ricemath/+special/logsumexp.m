function [y, err] = logsumexp(x)
%LOGSUMEXP Special function logsumexp: ln of the sum of exp(x), without overflow.
%   Y = ricemath.special.logsumexp(x) calls the ricemath special C library.
%
%   Inputs (real numeric, dimensionless):
%     x  real numeric vector
%
%   Outputs:
%     y  scalar; double, or single when any input is single.
%     err  empty on success; C status and detail on failure (y is empty).
%
%   Errors:
%     ricemath:special:<kind name>  with the error detail text of the C library
%     (invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error).
%
% Copyright (c) 2026 Kevin J. Rice

    [y, ~, err] = ricemath_special_vector_call('logsumexp', nargout >= 2, x);
end
