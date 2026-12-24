function [y, err] = ricemath_special_call(name, outputs, varargin)
    % RICEMATH_SPECIAL_CALL Call one function of the ricemath special MEX gateway.
    %   Y = ricemath_special_call(NAME, OUTPUTS, X1, ...) checks inputs, calls the gateway and
    %   gives Y in the shape of the inputs; Y is single when any input is single.
    %
    %   Inputs:
    %     outputs  number of outputs requested by the public caller
    %     name  character vector, the function name in the gateway table
    %     x1... real numeric or logical arrays (dimensionless); scalars broadcast
    %
    %   Outputs:
    %     y  double or single array, empty on a C error
    %     err  empty on success, otherwise the C status and detail; returned when OUTPUTS is 2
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
            if isstruct(v)
                [y, err] = measured_call(name, use_single, varargin, k);
                return
            end
            error('ricemath:special:usage', 'inputs must be real numeric arrays');
        end
        use_single = use_single || isa(v, 'single');
        varargin{k} = full(double(v));
    end
    [y, err] = ricemath_special_mex(name, double(use_single), varargin{:});
    if ~isempty(err)
        switch err.kind_name
            case 'invalid_input'
                err.message = ['invalid input ' err.field ': ' err.reason];
            case 'no_value'
                err.message = ['no value: ' err.reason];
            case 'no_convergence'
                err.message = ['no convergence: ' err.reason];
            otherwise
                err.message = err.reason;
        end
        if outputs < 2
            error(['ricemath:special:' err.kind_name], '%s', err.message);
        end
        return
    end
    if use_single
        y = single(y);
    end
end
