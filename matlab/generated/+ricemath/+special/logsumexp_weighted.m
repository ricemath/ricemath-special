function [y, sign, err] = logsumexp_weighted(x, w)
%LOGSUMEXP_WEIGHTED Special function logsumexp_weighted: ln of the absolute weighted sum of exp(x).
%   Y = ricemath.special.logsumexp_weighted(x, w) calls the ricemath special C library.
%
%   Inputs (real numeric, dimensionless):
%     x  real numeric vector
%     w  real numeric vector of the size of x
%
%   Outputs:
%     y  scalar; double, or single when any input is single.
%     sign  scalar, the sign of the weighted sum (-1, 0 or 1).
%     err  third output: empty on success, C status and detail on failure.
%
%   Errors:
%     ricemath:special:<kind name>  with the error detail text of the C library
%     (invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error).
%
% Copyright (c) 2026 Kevin J. Rice

    [y, sign, err] = ricemath_special_vector_call('logsumexp_weighted', nargout >= 3, x, w);
end
