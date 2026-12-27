function [y, err] = airy_bip_zeros(len)
%AIRY_BIP_ZEROS Special function airy_bip_zeros: the first len negative zeros of Bi'.
%   Y = ricemath.special.airy_bip_zeros(len) calls the ricemath special C library.
%
%   Inputs (real numeric, dimensionless):
%     len  integer scalar, 0 to 16777216; the number of values
%
%   Outputs:
%     y  row vector of len values; double, or single when any input is single.
%     err  empty on success; C status and detail on failure (y is empty).
%
%   Errors:
%     ricemath:special:<kind name>  with the error detail text of the C library
%     (invalid_input, no_value, no_convergence, null_pointer, panic, unknown_error).
%
% Copyright (c) 2026 Kevin J. Rice

    [y, ~, err] = ricemath_special_vector_call('airy_bip_zeros', nargout >= 2, len);
end
