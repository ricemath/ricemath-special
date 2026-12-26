function test_part1()
    % TEST_PART1 Tests of the MEX gateway and the generated ricemath.special wrappers.
    %   Run with test('test_part1') or through run_tests.
    %
    %   Errors: a failed %!test block is reported by test().
    %
    % Copyright (c) 2026 Kevin J. Rice

    test('test_part1');
end

%!function w = words(y)
%!  % Little-endian 32-bit words of a double: [low high].
%!  w = typecast(y, 'uint32');
%!  [~, ~, endian] = computer();
%!  if endian == 'B'
%!    w = fliplr(w);
%!  end
%!endfunction

%!test
%! % Expected words come from one run of the Rust C library (f64 and f32 exports).
%! assert(words(ricemath.special.gamma(5.5)), uint32([611793394 1078602720]));
%! assert(words(ricemath.special.erf(0.5)), uint32([1545137618 1071687663]));
%! assert(words(ricemath.special.digamma(2.5)), uint32([1525754720 1072070722]));
%! s = ricemath.special.gamma(single(5.5));
%! assert(class(s), 'single');
%! assert(typecast(s, 'uint32'), uint32(1112628993));

%!test
%! x = reshape((1:6) / 4, 2, 3);
%! y = ricemath.special.erf(x);
%! assert(size(y), [2 3]);
%! b = ricemath.special.beta(2, [1; 2; 3]);
%! assert(size(b), [3 1]);
%! assert(b(2), ricemath.special.beta(2, 2));

%!test
%! try
%!   ricemath.special.erf_inv(2);
%!   assert(false);
%! catch err
%!   assert(err.identifier, 'ricemath:special:invalid_input');
%! end

%!test
%! text = fileread(fullfile(fileparts(which('test_part1')), '..', '..', 'Cargo.toml'));
%! tok = regexp(text, 'version\s*=\s*"([^"]+)"', 'tokens', 'once');
%! assert(ricemath.special.version(), tok{1});

%!test
%! root = fullfile(fileparts(which('test_part1')), '..', '..');
%! [status, out] = system(['python3 -I "' fullfile(root, 'tools', 'matlab', 'gen_mex.py') ...
%!                         '" --list']);
%! assert(status, 0);
%! names = strsplit(strtrim(out), "\n");
%! % Pointer-and-length functions run through ricemath_special_vector_call, not the table.
%! plain = names(cellfun(@isempty, regexp(names, '(_fill|_zeros)$|^logsumexp', 'once')));
%! assert(sort(plain), sort(ricemath_special_mex('functions')));
%! for k = 1:numel(names)
%!   f = fullfile(root, 'matlab', 'generated', '+ricemath', '+special', [names{k} '.m']);
%!   assert(exist(f, 'file'), 2);
%! end
