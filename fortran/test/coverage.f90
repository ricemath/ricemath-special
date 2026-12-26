! Coverage test: every function of the C header has a Fortran generic rm_<name>, or is in
! the list of exceptions below (each group with its reason). The test reads the C header
! (first argument, default ../capi/include/ricemath_special.h) and the module source
! (second argument, default src/ricemath_special.f90). It fails and names each function
! that is missing. A second check removes one generic from a copy of the source text in
! memory and expects the check to name it.
program coverage
  implicit none
<<<<<<< HEAD
  integer, parameter :: nexc = 43
  ! Exceptions, with the reason of each group. A group is not written yet only when a later
  ! task row owns it; the reason names that family:
  ! - Bessel of integer order (bessel_in .. bessel_yn): the C functions take an integer order
  !   and give no fill form; the owner row for the Fortran integer-order Bessel family is open.
  ! - Integrals (sine, cosine, hyperbolic, logarithmic, trigonometric f and g), complex error
  !   functions, Faddeeva, Voigt, exponential integrals Ei, Fresnel, Lambert W and Wright omega:
  !   these families return complex values, pairs or branch choices that the one-value module
  !   interface does not carry yet; each family has its own row.
=======
  integer, parameter :: nexc = 83
  ! Exceptions, with the reason of each group:
  ! - Bessel of integer order and spherical Bessel (bessel_in .. spherical_bessel_y): these
  !   take an integer order argument; the order is part of a later Fortran part.
  ! - Integrals, entropy, power and log-sum helpers, sinc, complex error functions, Voigt,
  !   exponential integrals, Fresnel, Lambert W and Wright omega: the families are outside
  !   the 42 functions of part 1 (airy, Bessel of order 0 and 1, Bessel fill, stable helpers).
  ! - Hypergeometric, polylogarithm, Fermi-Dirac and Bose-Einstein, complex zeta, Riemann-Siegel,
  !   Hardy Z, Gram points, zeta zeros, Stieltjes constants and Dirichlet functions: these families
  !   are outside part 1.
  ! - function_id, function_count, function_arity, function_name and call_batch: the registry and
  !   the bulk call are reached through rm_call_array (see the test bulk), not through a generic.
>>>>>>> origin/dev-001
  ! Remove a name from this list when the module gets the function: the test fails on a name
  ! that is in the list and also in the module.
  character(len=32), parameter :: exceptions(nexc) = [character(len=32) :: &
    'bessel_in', 'bessel_ine', 'bessel_jn', 'bessel_kn',&
<<<<<<< HEAD
    'bessel_kne', 'bessel_yn', 'cos_integral', 'cos_integral_cin',&
    'cosh_integral', 'sin_integral', 'sin_integral_si', 'sin_cos_integral',&
    'sinh_integral', 'log_integral', 'log_integral_offset', 'trig_integral_f',&
    'trig_integral_g', 'erf_complex', 'erfc_complex', 'erfi_complex',&
    'faddeeva_w', 'voigt_profile', 'voigt_profile_dgamma', 'voigt_profile_dsigma',&
    'voigt_profile_dx', 'expint_ei', 'expint_ei_scaled', 'expint_ein',&
    'fresnel', 'fresnel_c', 'fresnel_f', 'fresnel_g',&
    'fresnel_s', 'lambert_w0', 'lambert_w0_branch', 'lambert_w0_prime',&
    'lambert_w0_prime_branch', 'lambert_wm1', 'lambert_wm1_branch', 'lambert_wm1_prime',&
    'lambert_wm1_prime_branch', 'wright_omega', 'wright_omega_prime']
  character(len=:), allocatable :: header, source, broken, uheader
  character(len=1024) :: hpath, spath, upath
  integer :: failures, nfound, p, nmiss
=======
    'bessel_kne', 'bessel_yn', 'spherical_bessel_j', 'spherical_bessel_y',&
    'cos_integral', 'cos_integral_cin', 'cosh_integral', 'sin_integral',&
    'sin_integral_si', 'sin_cos_integral', 'sinh_integral', 'log_integral',&
    'log_integral_offset', 'trig_integral_f', 'trig_integral_g', 'entr',&
    'rel_entr', 'xlogy', 'xlog1py', 'powm1',&
    'sqrt1pm1', 'sinc', 'sinc_pi', 'logsubexp',&
    'logsumexp', 'logsumexp_weighted', 'erf_complex', 'erfc_complex',&
    'erfi_complex', 'faddeeva_w', 'voigt_profile', 'voigt_profile_dgamma',&
    'voigt_profile_dsigma', 'voigt_profile_dx', 'expint_ei', 'expint_ei_scaled',&
    'expint_ein', 'fresnel', 'fresnel_c', 'fresnel_f',&
    'fresnel_g', 'fresnel_s', 'lambert_w0', 'lambert_w0_branch',&
    'lambert_w0_prime', 'lambert_w0_prime_branch', 'lambert_wm1', 'lambert_wm1_branch',&
    'lambert_wm1_prime', 'lambert_wm1_prime_branch', 'wright_omega', 'wright_omega_prime',&
    'hyp1f1', 'hyp1f1_regularized', 'hyperu', 'ln_hyp1f1',&
    'hyp2f1', 'hyp2f1_regularized', 'polylog', 'fermi_dirac',&
    'fermi_dirac_minus_half', 'fermi_dirac_half', 'fermi_dirac_three_halves', 'bose_einstein',&
    'zeta_complex', 'hurwitz_zeta_complex', 'riemann_siegel_theta', 'hardy_z',&
    'gram_point', 'zeta_zero', 'stieltjes_gamma', 'dirichlet_l',&
    'dirichlet_character_value', 'dirichlet_character_info', 'function_id', 'function_count',&
    'function_arity', 'function_name', 'call_batch']
  character(len=:), allocatable :: header, source, broken
  character(len=1024) :: hpath, spath
  integer :: failures, nfound, p
>>>>>>> origin/dev-001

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
    call scan(header, broken, nfound, p, .false.)
    if (p /= 1) then
      failures = failures + 1
      print '(a,i0,a)', 'coverage: FAILED: the broken copy gave ', p, ' failures, expected 1'
    end if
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
                index(text, 'function rm_'//name//'(') > 0
  end function in_module

  ! Walk the header: each token rm_special_<name>( without the suffix _f32 is one function.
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
      if (len_trim(name) > 4) then
        if (name(len_trim(name) - 3:len_trim(name)) == '_f32') cycle
      end if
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
      count = count + 1
      if (index(src, 'function c_p_'//h(start:q - 11)//'(') == 0) then
        nfail = nfail + 1
        if (verbose) print '(a)', 'coverage: FAILED: the measured form of '//h(start:q - 11)//' is not in the Fortran module'
      end if
    end do
  end subroutine scan_measured

end program coverage
