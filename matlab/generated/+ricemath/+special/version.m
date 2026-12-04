function v = version()
%VERSION Version text of the ricemath special C library.
%   V = ricemath.special.version() returns the version as a character vector.
%
%   Outputs:
%     v  character vector, for example 0.1.0.
%
%   Errors: none.
%
% Copyright (c) 2026 Kevin J. Rice

    v = ricemath_special_mex('version');
end
