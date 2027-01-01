! Coverage test: every function of the C header has a Fortran generic rm_<name>, or is in
! the list of exceptions below (each group with its reason). The test reads the C header
! (first argument, default ../capi/include/ricemath_special.h) and the module source
! (second argument, default src/ricemath_special.f90). It fails and names each function
! that is missing. A second check removes one generic from a copy of the source text in
! memory and expects the check to name it.
program coverage
  implicit none
  integer, parameter :: nexc = 6
  ! C-only bulk helpers and registry internals keep their exceptions.
  ! The functions that were listed here before (integrals, Voigt, Wright omega, polylog,
  ! complex zeta, zeta zeros, Stieltjes constants, summary merge) now have a generic.
  character(len=32), parameter :: exceptions(nexc) = [character(len=32) :: &
    'function_id', 'function_arity', &
    'call_batch', 'call_batch_stats', 'summary_init', 'summary_values_get']
  character(len=:), allocatable :: header, source, broken, uheader
  character(len=1024) :: hpath, spath, upath
  integer :: failures, nfound, p, nmiss

  failures = 0
  call get_command_argument(1, hpath)
  if (len_trim(hpath) == 0) hpath = '../capi/include/ricemath_special.h'
  call get_command_argument(2, spath)
  if (len_trim(spath) == 0) spath = 'src/ricemath_special.f90'
  call slurp(trim(hpath), header)
  call slurp(trim(spath), source)

  ! Given the real module, when the header is read, then no function is missing.
  call scan(header, source, nfound, failures, .true.)
  if (nfound < 100) then
    failures = failures + 1
    print '(a)', 'coverage: FAILED: too few functions found in the header'
  end if

  ! Given a copy of the module without rm_airy_ai, when the check runs, then it names airy_ai.
  p = index(source, new_line('a')//'  interface rm_airy_ai'//new_line('a'))
  if (p == 0) then
    failures = failures + 1
    print '(a)', 'coverage: FAILED: the module has no generic rm_airy_ai'
  else
    broken = source(:p - 1)//new_line('a')//'  interface rm_removed_airy_ai'// &
             source(p + len(new_line('a')//'  interface rm_airy_ai'):)
    nfound = 0
    call scan('rm_special_airy_ai(', broken, nfound, p, .false.)
    if (p /= 1) then
      failures = failures + 1
      print '(a,i0,a)', 'coverage: FAILED: the broken copy gave ', p, ' failures, expected 1'
    end if
  end if

  ! Given a bound plain function, when its deferred number forms appear, then they are accepted.
  broken = new_line('a')//'  interface rm_gamma'//new_line('a')// &
           '  interface rm_erf'//new_line('a')
  call scan('rm_special_gamma_f32( rm_special_gamma_as_ratio( rm_special_gamma_i64( rm_special_erf_ratio(', &
            broken, nfound, nmiss, .false.)
  if (nmiss /= 0 .or. nfound /= 0) then
    failures = failures + 1
    print '(a)', 'coverage: FAILED: deferred number forms require their plain binding'
  end if

  ! Given absent plain bindings or an unknown suffix, when scanned, then each remains an error.
  call scan('rm_special_absent_f32( rm_special_absent_ratio( rm_special_absent_i64( '// &
            'rm_special_gamma_other( rm_special_gamma_ratio(', broken, nfound, nmiss, .false.)
  if (nmiss /= 5 .or. nfound /= 5) then
    failures = failures + 1
    print '(a)', 'coverage: FAILED: orphan forms and the plain gamma_ratio must remain errors'
  end if
  call scan('rm_special_gamma_as_ratio(', '', nfound, nmiss, .false.)
  if (nmiss /= 1 .or. nfound /= 1) then
    failures = failures + 1
    print '(a)', 'coverage: FAILED: gamma_as_ratio requires the plain gamma binding'
  end if

  ! Given the uncertain header, when it is read, then each _propagate function has a binding
  ! c_p_<name> in the module.
  call get_command_argument(3, upath)
  if (len_trim(upath) == 0) upath = '../capi/include/ricemath_special_uncertain.h'
  call slurp(trim(upath), uheader)
  call scan_measured(uheader, source, nfound, nmiss, .true.)
  failures = failures + nmiss
  if (nfound < 40) then
    failures = failures + 1
    print '(a)', 'coverage: FAILED: too few measured functions found in the uncertain header'
  end if
  ! Given a copy of the module without c_p_dilog, when the check runs, then it names dilog.
  p = index(source, 'function c_p_dilog(')
  if (p == 0) then
    failures = failures + 1
    print '(a)', 'coverage: FAILED: the module has no binding c_p_dilog'
  else
    broken = source(:p - 1)//'function c_p_removed('//source(p + len('function c_p_dilog('):)
    call scan_measured(uheader, broken, nfound, nmiss, .false.)
    if (nmiss /= 1) then
      failures = failures + 1
      print '(a,i0,a)', 'coverage: FAILED: the broken copy gave ', nmiss, ' measured failures, expected 1'
    end if
  end if

  if (failures /= 0) stop 1
  print '(a)', 'coverage: ok'

contains

  subroutine slurp(path, text)
    character(len=*), intent(in) :: path
    character(len=:), allocatable, intent(out) :: text
    integer :: unit, n
    open (newunit=unit, file=path, access='stream', form='unformatted', status='old', action='read')
    inquire (unit=unit, size=n)
    allocate (character(len=n) :: text)
    read (unit) text
    close (unit)
  end subroutine slurp

  logical function is_exception(name)
    character(len=*), intent(in) :: name
    is_exception = any(exceptions == name)
  end function is_exception

  logical function in_module(name, text)
    character(len=*), intent(in) :: name, text
    in_module = index(text, new_line('a')//'  interface rm_'//name//new_line('a')) > 0 .or. &
                index(text, 'function rm_'//name//'(') > 0 .or. &
                index(text, 'subroutine rm_'//name//'(') > 0
  end function in_module

  logical function deferred_form(name, src)
    character(len=*), intent(in) :: name, src
    integer :: n, suffix
    deferred_form = .false.
    if (name == 'gamma_ratio') return
    if (name == 'gamma_as_ratio') then
      deferred_form = in_module('gamma', src)
      return
    end if
    n = len_trim(name)
    suffix = 0
    if (n > 4) then
      if (name(n - 3:n) == '_f32' .or. name(n - 3:n) == '_i64') suffix = 4
    end if
    if (n > 6) then
      if (name(n - 5:n) == '_ratio') suffix = 6
    end if
    ! The number forms of this language come with their own task.
    if (suffix > 0) deferred_form = in_module(name(:n - suffix), src)
  end function deferred_form

  ! Walk the header: each token rm_special_<name>( needs a binding or a justified exception.
  subroutine scan(h, src, count, nfail, verbose)
    character(len=*), intent(in) :: h, src
    integer, intent(out) :: count, nfail
    logical, intent(in) :: verbose
    character(len=*), parameter :: key = 'rm_special_'
    integer :: pos, start, i, q
    character(len=96) :: name
    character(len=:), allocatable :: seen
    allocate (character(len=0) :: seen)
    count = 0
    nfail = 0
    pos = 1
    do
      i = index(h(pos:), key)
      if (i == 0) exit
      start = pos + i - 1 + len(key)
      q = start
      do while (q <= len(h))
        if (.not. (h(q:q) >= 'a' .and. h(q:q) <= 'z' .or. h(q:q) >= '0' .and. h(q:q) <= '9' .or. h(q:q) == '_')) exit
        q = q + 1
      end do
      pos = q
      if (q > len(h)) cycle
      if (h(q:q) /= '(') cycle
      name = h(start:q - 1)
      if (deferred_form(trim(name), src)) cycle
      if (index(seen, '|'//trim(name)//'|') > 0) cycle
      seen = seen//'|'//trim(name)//'|'
      count = count + 1
      if (in_module(trim(name), src)) then
        if (is_exception(trim(name)) .and. verbose) then
          nfail = nfail + 1
          print '(a)', 'coverage: FAILED: '//trim(name)//' is in the module and in the exception list'
        end if
      else if (.not. is_exception(trim(name))) then
        nfail = nfail + 1
        if (verbose) print '(a)', 'coverage: FAILED: the function '//trim(name)//' is not in the Fortran module'
      end if
    end do
  end subroutine scan

  ! Each token rm_special_<name>_propagate( of the uncertain header needs function c_p_<name>( in src.
  subroutine scan_measured(h, src, count, nfail, verbose)
    character(len=*), intent(in) :: h, src
    integer, intent(out) :: count, nfail
    logical, intent(in) :: verbose
    character(len=*), parameter :: key = 'rm_special_', tail = '_propagate('
    integer :: pos, start, q, i
    count = 0
    nfail = 0
    pos = 1
    do
      i = index(h(pos:), key)
      if (i == 0) exit
      start = pos + i - 1 + len(key)
      q = start
      do while (q <= len(h))
        if (.not. (h(q:q) >= 'a' .and. h(q:q) <= 'z' .or. h(q:q) >= '0' .and. h(q:q) <= '9' .or. h(q:q) == '_')) exit
        q = q + 1
      end do
      pos = q
      if (q > len(h)) exit
      if (h(q:q) /= '(') cycle
      if (q - start <= 10) cycle
      if (h(q - 10:q - 1) /= '_propagate') cycle
      if (index(h(start:q - 11), '_f32') > 0) cycle
      ! A measured binding requires a nominal Fortran function.
      if (.not. in_module(h(start:q - 11), src)) cycle
      count = count + 1
      if (index(src, 'function c_p_'//h(start:q - 11)//'(') == 0) then
        nfail = nfail + 1
        if (verbose) print '(a)', 'coverage: FAILED: the measured form of '//h(start:q - 11)//' is not in the Fortran module'
      end if
    end do
  end subroutine scan_measured

end program coverage
