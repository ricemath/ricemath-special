! Uncertain calls: measured inputs, the note, the correlation argument and the reference table.
! Run: fpm test uncertain -- <path of tests/data/uncertain_reference.tsv>
program uncertain
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan, ieee_positive_inf
  use, intrinsic :: iso_fortran_env, only: int64
  use ricemath_special
  implicit none
  integer :: failures
  failures = 0

  call scenario_plain_resolves()
  call scenario_correlation()
  call scenario_bad_std_dev()
  call scenario_near_limit()
  call scenario_jump()
  call scenario_reference_table()

  if (failures /= 0) then
    print '(a,i0,a)', 'uncertain: ', failures, ' failures'
    stop 1
  end if
  print '(a)', 'uncertain: ok'

contains

  subroutine check(ok, label)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: label
    if (.not. ok) then
      failures = failures + 1
      print '(2a)', 'FAIL: ', label
    end if
  end subroutine check

  logical function same_bits(a, b)
    real(c_double), intent(in) :: a, b
    same_bits = transfer(a, 0_int64) == transfer(b, 0_int64)
  end function same_bits

  logical function close(a, b, tol)
    real(c_double), intent(in) :: a, b, tol
    close = abs(a - b) <= tol * max(abs(b), 1.0e-300_c_double)
  end function close

  ! Given the generic names, when the plain and the measured call run, then the plain call
  ! keeps its result bits and the value of the measured result has the same bits.
  subroutine scenario_plain_resolves()
    real(c_double) :: plain
    type(measured_result) :: res
    integer :: st, st2
    call rm_gamma(2.5_c_double, plain, st)
    call rm_gamma(measured(2.5_c_double, 0.01_c_double), res, st2)
    call check(st == 0 .and. st2 == 0, 'plain resolves: status')
    call check(same_bits(plain, res%value), 'plain resolves: same bits')
    call check(res%note_kind == rm_note_none .and. len(rm_note_text(res)) == 0, 'plain resolves: no note')
    call rm_beta(2.5_c_double, 3.5_c_double, plain, st)
    call rm_beta(measured(2.5_c_double, 0.0_c_double), measured(3.5_c_double, 0.0_c_double), res, st2)
    call check(same_bits(plain, res%value), 'plain resolves: beta bits')
    call check(res%std_dev == 0.0_c_double, 'plain resolves: exact inputs give std_dev 0')
  end subroutine scenario_plain_resolves

  ! Given a correlation matrix and one left out, when erf-like beta runs, then the variance follows
  ! the sum formula and the identity is used when it is left out.
  subroutine scenario_correlation()
    type(measured_result) :: r0, r1, r2
    real(c_double) :: c(2, 2), var
    integer :: st
    type(measured) :: a, b
    a = measured(2.5_c_double, 0.1_c_double)
    b = measured(3.5_c_double, 0.2_c_double)
    c = reshape([1.0_c_double, 0.5_c_double, 0.5_c_double, 1.0_c_double], [2, 2])
    call rm_beta(a, b, r0, st)
    call check(st == 0, 'correlation: status')
    call rm_beta(a, b, r1, st, correlation=reshape([1.0_c_double, 0.0_c_double, 0.0_c_double, 1.0_c_double], [2, 2]))
    call check(close(r0%std_dev, r1%std_dev, 1.0e-14_c_double), 'correlation: identity when left out')
    var = (r0%gradient(1)*a%std_dev)**2 + (r0%gradient(2)*b%std_dev)**2
    call check(close(r0%std_dev, sqrt(var), 1.0e-12_c_double), 'correlation: sum formula without r')
    call rm_beta(a, b, r2, st, correlation=c)
    var = var + 2*0.5_c_double*r2%gradient(1)*r2%gradient(2)*a%std_dev*b%std_dev
    call check(st == 0 .and. close(r2%std_dev, sqrt(var), 1.0e-12_c_double), 'correlation: sum formula with r')
    call rm_beta(a, b, r2, st, correlation=reshape([1.0_c_double], [1, 1]))
    call check(st == rm_invalid_correlation, 'correlation: wrong shape is an error')
  end subroutine scenario_correlation

  ! Given a std_dev that is negative, infinite or NaN, when the call runs, then the error names std_dev.
  subroutine scenario_bad_std_dev()
    type(measured_result) :: res
    type(rm_error_detail) :: det
    real(c_double) :: bad(3)
    integer :: st, i
    bad = [-1.0_c_double, ieee_value(1.0_c_double, ieee_positive_inf), ieee_value(1.0_c_double, ieee_quiet_nan)]
    do i = 1, 3
      call rm_gamma(measured(2.5_c_double, bad(i)), res, st, detail=det)
      call check(rm_error_kind(st) == rm_invalid_input .and. rm_detail_field(det) == 'std_dev', 'bad std_dev')
    end do
  end subroutine scenario_bad_std_dev

  ! Given an input within 2 std_dev of its limit, when the call runs, then the result is complete with
  ! status 0 and a near_limit note that names the input.
  subroutine scenario_near_limit()
    type(measured_result) :: res
    integer :: st
    call rm_gamma_p(measured(2.0_c_double, 0.0_c_double), measured(0.01_c_double, 0.01_c_double), res, st)
    call check(st == 0, 'near_limit: success status')
    call check(res%note_kind == rm_note_near_limit .and. trim(res%note_input) == 'x', 'near_limit: names x')
    call check(rm_note_text(res) == 'near_limit: x', 'near_limit: note text')
    call check(res%std_dev > 0 .and. res%std_dev == res%std_dev, 'near_limit: full result')
  end subroutine scenario_near_limit

  ! Given a JUMP, when the only output is unavailable, then the call gives an error.
  subroutine scenario_jump()
    type(measured_result) :: res
    integer :: st
    call rm_digamma(measured(-1.01_c_double, 0.01_c_double), res, st)
    call check(rm_error_kind(st) == rm_unavailable, 'jump: only output unavailable is an error')
  end subroutine scenario_jump

  subroutine call_by_name(name, x, sd, res, st)
    character(len=*), intent(in) :: name
    real(c_double), intent(in) :: x(3), sd
    type(measured_result), intent(out) :: res
    integer, intent(out) :: st
    type(measured) :: m(3)
    integer :: i
    do i = 1, 3
      m(i) = measured(x(i), sd)
    end do
    select case (name)
    case ('gamma'); call rm_gamma(m(1), res, st)
    case ('ln_gamma'); call rm_ln_gamma(m(1), res, st)
    case ('digamma'); call rm_digamma(m(1), res, st)
    case ('trigamma'); call rm_trigamma(m(1), res, st)
    case ('erf'); call rm_erf(m(1), res, st)
    case ('erfc'); call rm_erfc(m(1), res, st)
    case ('erfcx'); call rm_erfcx(m(1), res, st)
    case ('dawson'); call rm_dawson(m(1), res, st)
    case ('beta'); call rm_beta(m(1), m(2), res, st)
    case ('ln_beta'); call rm_ln_beta(m(1), m(2), res, st)
    case ('gamma_ratio'); call rm_gamma_ratio(m(1), m(2), res, st)
    case ('pochhammer'); call rm_pochhammer(m(1), m(2), res, st)
    case ('gamma_p'); call rm_gamma_p(m(1), m(2), res, st)
    case ('gamma_q'); call rm_gamma_q(m(1), m(2), res, st)
    case ('gamma_p_inv'); call rm_gamma_p_inv(m(1), m(2), res, st)
    case ('gamma_q_inv'); call rm_gamma_q_inv(m(1), m(2), res, st)
    case ('beta_inc'); call rm_beta_inc(m(1), m(2), m(3), res, st)
    case ('beta_inc_inv'); call rm_beta_inc_inv(m(1), m(2), m(3), res, st)
    case default; st = -1; res = measured_result()
    end select
  end subroutine call_by_name

  ! Given the reference table, when the measured calls run with std_dev 0.01, then value and gradient agree.
  subroutine scenario_reference_table()
    character(len=2048) :: path, line, nm
    character(len=1) :: tab
    integer :: unit, ios, t1, t2, t3, n, i, st, rows, k
    real(c_double) :: x(3), d(3), v
    type(measured_result) :: res
    tab = achar(9)
    call get_command_argument(1, path)
    if (len_trim(path) == 0) call get_environment_variable('RICEMATH_SPECIAL_UNCERTAIN_REFERENCE', path)
    open (newunit=unit, file=trim(path), status='old', action='read', iostat=ios)
    call check(ios == 0, 'reference table: cannot open the file')
    if (ios /= 0) return
    rows = 0
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#') cycle
      t1 = index(line, tab)
      if (t1 == 0) cycle
      nm = line(1:t1 - 1)
      k = len_trim(nm)
      if (k <= 10) cycle
      if (nm(k - 9:k) /= '_propagate') cycle
      nm = nm(1:k - 10)
      t2 = t1 + index(line(t1 + 1:), tab)
      t3 = t2 + index(line(t2 + 1:), tab)
      x = 0; d = 0
      call split_bar(line(t1 + 1:t2 - 1), x, n)
      read (line(t2 + 1:t3 - 1), *) v
      call split_bar(line(t3 + 1:), d, n)
      call call_by_name(trim(nm), x, 0.01_c_double, res, st)
      if (st == -1) cycle
      if (st /= 0) cycle   ! a pole or an unavailable output has no value to compare
      rows = rows + 1
      call check(close(res%value, v, 1.0e-12_c_double) .or. abs(res%value - v) < 1.0e-300_c_double, &
                 'reference table value ' // trim(nm))
      if (res%note_kind == rm_note_none) then
        do i = 1, n
          if (d(i) /= d(i)) cycle
          call check(close(res%gradient(i), d(i), 1.0e-6_c_double) .or. abs(res%gradient(i) - d(i)) < 1.0e-12_c_double, &
                     'reference table gradient ' // trim(nm))
        end do
      end if
    end do
    close (unit)
    call check(rows > 50, 'reference table: rows compared')
  end subroutine scenario_reference_table

  subroutine split_bar(s, out, n)
    character(len=*), intent(in) :: s
    real(c_double), intent(inout) :: out(3)
    integer, intent(out) :: n
    integer :: i, start, ios
    n = 0
    start = 1
    do i = 1, len(s) + 1
      if (i > len(s) .or. s(min(i, len(s)):min(i, len(s))) == '|') then
        n = n + 1
        if (n > 3) stop 2
        if (trim(s(start:i - 1)) == '-') then
          out(n) = ieee_value(1.0_c_double, ieee_quiet_nan)   ! no slope for this input
        else
          read (s(start:i - 1), *, iostat=ios) out(n)
          if (ios /= 0) then
            print '(2a)', 'cannot read: ', trim(s)
            stop 2
          end if
        end if
        start = i + 1
      end if
    end do
  end subroutine split_bar

end program uncertain
