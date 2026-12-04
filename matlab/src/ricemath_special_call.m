function y = ricemath_special_call(name, varargin)
    % RICEMATH_SPECIAL_CALL Call one function of the ricemath special MEX gateway.
    %   Y = ricemath_special_call(NAME, X1, ...) checks the inputs, calls the gateway and
    %   gives Y in the shape of the inputs; Y is single when any input is single.
    %
    %   Inputs:
    %     name  character vector, the function name in the gateway table
    %     x1... real numeric or logical arrays (dimensionless); scalars broadcast
    %
    %   Outputs:
    %     y  double or single array
    %
    %   Errors:
    %     ricemath:special:usage  an input is not real numeric, or the sizes differ
    %     ricemath:special:<kind name>  a status of the C library
    %
    % Copyright (c) 2026 Kevin J. Rice

    use_single = false;
    for k = 1:numel(varargin)
        v = varargin{k};
        if ~((isnumeric(v) || islogical(v)) && isreal(v))
            error('ricemath:special:usage', 'inputs must be real numeric arrays');
        end
        use_single = use_single || isa(v, 'single');
        varargin{k} = full(double(v));
    end
    y = ricemath_special_mex(name, double(use_single), varargin{:});
    if use_single
        y = single(y);
    end
end
