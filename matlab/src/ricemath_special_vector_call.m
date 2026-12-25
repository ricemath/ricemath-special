function [y, sign_out, err] = ricemath_special_vector_call(name, keep_err, varargin)
    % RICEMATH_SPECIAL_VECTOR_CALL Call a pointer-and-length function of the MEX gateway.
    %   [Y, SIGN, ERR] = ricemath_special_vector_call(NAME, KEEP_ERR, A, B) checks the inputs,
    %   calls the gateway and gives the result. Y is single when any input is single.
    %
    %   Inputs:
    %     name  character vector, the function name (logsumexp, a fill or a zeros function)
    %     keep_err  true when the caller asked for err, so an error is returned, not thrown
    %     a, b  real numeric arrays; b is empty for the functions with one input
    %
    %   Outputs:
    %     y  double or single, empty on a C error
    %     sign_out  sign of the weighted sum; empty for the other functions
    %     err  empty on success, otherwise the C status and detail
    %
    %   Errors:
    %     ricemath:special:usage  an input is not real numeric
    %     ricemath:special:<kind name>  a status of the C library
    %
    % Copyright (c) 2026 Kevin J. Rice

    use_single = false;
    args = {[], []};
    for k = 1:numel(varargin)
        v = varargin{k};
        if ~((isnumeric(v) || islogical(v)) && isreal(v))
            error('ricemath:special:usage', 'inputs must be real numeric arrays');
        end
        use_single = use_single || isa(v, 'single');
        args{k} = full(double(v(:)));
    end
    [r, err] = ricemath_special_mex('vector', name, double(use_single), args{1}, args{2});
    y = [];
    sign_out = [];
    if ~isempty(err)
        if ~keep_err
            error(['ricemath:special:' err.kind_name], '%s', [err.kind_name ': ' err.reason]);
        end
        err.message = [err.kind_name ': ' err.reason];
        return
    end
    y = r;
    if strcmp(name, 'logsumexp_weighted')
        y = r(1);
        sign_out = r(2);
    elseif strcmp(name, 'logsumexp')
        y = r(1);
    end
    if use_single
        y = single(y);
    end
end
