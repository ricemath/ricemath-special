function test_coverage()
    % TEST_COVERAGE Every function of the C header has a wrapper, or is in the exception list.
    %   Reads capi/include/ricemath_special.h and the folder matlab/generated/+ricemath/+special.
    %   A second check removes one name from the folder listing and expects the check to name it.
    % Copyright (c) 2026 Kevin J. Rice
    root = fullfile(fileparts(mfilename('fullpath')), '..', '..');
    header = fileread(fullfile(root, 'capi', 'include', 'ricemath_special.h'));
    tokens = regexp(header, 'rm_special_([a-z0-9_]+)\(', 'tokens');
    names = unique(cellfun(@(t) t{1}, tokens, 'UniformOutput', false));
    names = names(cellfun(@isempty, regexp(names, '_f32$', 'once')));
    folder = fullfile(root, 'matlab', 'generated', '+ricemath', '+special');
    listing = dir(fullfile(folder, '*.m'));
    present = cellfun(@(f) f(1:end - 2), {listing.name}, 'UniformOutput', false);
    % Exceptions: C names that are not functions of the package. Each has a reason.
    %   version: the wrapper version.m is written by hand in the generator, so it is present.
    %   error_kind_name, note_text: helpers of the C library for error and note texts; the
    %   package gives the error text in the err output and the note in the warning.
    exceptions = {'error_kind_name', 'note_text'};
    assert(numel(names) > 100, 'too few functions found in the C header');
    missing = missing_names(names, present, exceptions);
    assert(isempty(missing), ['functions not in matlab/generated: ' strjoin(missing, ', ')]);
    % Given a folder listing without logsumexp, when the check runs, then it names logsumexp.
    broken = present(~strcmp(present, 'logsumexp'));
    missing = missing_names(names, broken, exceptions);
    assert(isequal(missing, {'logsumexp'}), 'the check did not name the removed function');
end

function missing = missing_names(names, present, exceptions)
    % MISSING_NAMES List the C names that have no wrapper and no exception.
    keep = ~ismember(names, present) & ~ismember(names, exceptions);
    missing = names(keep);
end

%!test
%! % Given the C header, when the generated folder is read, then no function is missing.
%! test_coverage();
