! Bessel functions of real order and Bessel zeros: replay of the reference files of tests/data
! (read in place), with the tolerances of the Rust tests, and one invalid input for each group.
program bessel_real
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan
  use ricemath_special
  implicit none
  character(len=512) :: root
  integer :: failures, answered, refused, zeros
  real(c_double) :: r, a, b
  real(c_float) :: r32
  integer :: status
  type(rm_error_detail) :: det
  real(c_double) :: z(20), one

  failures = 0
  call get_environment_variable('RICEMATH_SPECIAL_DATA', root)
  if (len_trim(root) == 0) root = '../tests/data'

  call replay_ik()
  call replay_jy()
  call replay_zeros()

  ! Given not-supported input, when J runs, then the status is no_value and the text says so.
  call rm_bessel_j_nu(-0.5_c_double, 0.0_c_double, r, status, det)
  call check(status /= 0 .and. rm_error_kind(status) == rm_no_value, 'J at x=0 with negative non-whole order is no_value')
  call check(index(rm_detail_reason(det), 'not supported') > 0, 'the reason says not supported')

  ! Given NaN or an order above 200, when the functions run, then the status is invalid_input.
  call rm_bessel_k_nu(ieee_value(1.0_c_double, ieee_quiet_nan), 1.0_c_double, r, status)
  call check(rm_error_kind(status) == rm_invalid_input, 'NaN order is invalid_input')
  call rm_bessel_i_nu(201.0_c_double, 1.0_c_double, r, status)
  call check(rm_error_kind(status) == rm_invalid_input, 'order 201 is invalid_input')
  call rm_bessel_jy_nu(0.5_c_double, -1.0_c_double, a, b, status)
  call check(rm_error_kind(status) == rm_invalid_input, 'negative x is invalid_input for the pair')
  call rm_bessel_j_zero(101, 1, r, status, det)
  call check(rm_error_kind(status) == rm_invalid_input, 'zero of order 101 is invalid_input')
  call check(index(rm_detail_reason(det), 'not supported') > 0, 'the zero reason says not supported')
  call rm_bessel_y_zero(0, 0, r, status)
  call check(rm_error_kind(status) == rm_invalid_input, 'zero index 0 is invalid_input')

  ! Given good input, when the single precision forms run, then the value is close.
  call rm_bessel_j_zero(0, 1, r32, status)
  call check(status == 0 .and. abs(r32 - 2.4048255_c_float) < 1.0e-5_c_float, 'single precision first zero of J0')
  call rm_bessel_j_zero(0, 1, r, status)
  call check(status == 0 .and. abs(r - 2.404825557695773_c_double) < 1.0e-15_c_double, 'first zero of J0 is 2.404825557695773')
  call rm_bessel_j_nu(0.5_c_float, 1.0_c_float, r32, status)
  call check(status == 0 .and. abs(r32 - 0.6713967_c_float) < 1.0e-5_c_float, 'single precision J_1/2(1)')

  ! Given a buffer, when the fill runs, then each value is the single call.
  call rm_bessel_j_zeros(3, z, status)
  call check(status == 0, 'fill of 20 zeros works')
  zeros = 0
  do answered = 1, 20
    call rm_bessel_j_zero(3, answered, one, status)
    if (status == 0 .and. one == z(answered)) zeros = zeros + 1
  end do
  call check(zeros == 20, 'the fill equals the single calls')

  if (failures /= 0) stop 1
  print '(a)', 'bessel_real: ok'

contains

  subroutine check(ok, label)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: label
    if (.not. ok) then
      failures = failures + 1
      print '(2a)', 'FAIL: ', label
    end if
  end subroutine check

  function near(got, want, bound) result(ok)
    real(c_double), intent(in) :: got, want, bound
    logical :: ok
    ok = abs(got - want) <= 1.0e-15_c_double
    if (.not. ok .and. want /= 0) ok = abs((got - want) / want) <= bound
  end function near

  function bound_for(nu, x) result(b)
    real(c_double), intent(in) :: nu, x
    real(c_double) :: b
    if (abs(nu - anint(nu)) < 1.0e-12_c_double) then
      b = 1.0e-14_c_double
    else if (abs(nu) >= 1 .and. x >= 0.5_c_double * abs(nu) .and. x <= 2 * abs(nu)) then
      b = 1.0e-13_c_double
    else
      b = 2.2e-15_c_double
    end if
  end function bound_for

  function opened(name) result(unit)
    character(len=*), intent(in) :: name
    integer :: unit, ios
    open (newunit=unit, file=trim(root)//'/'//name, status='old', action='read', iostat=ios)
    if (ios /= 0) then
      print '(2a)', 'bessel_real: cannot open ', trim(root)//'/'//name
      stop 2
    end if
  end function opened

  function value_of(text, ok) result(v)
    character(len=*), intent(in) :: text
    logical, intent(out) :: ok
    real(c_double) :: v
    integer :: ios
    v = 0
    ok = .false.
    if (trim(text) == '-') return
    read (text, *, iostat=ios) v
    ok = ios == 0
  end function value_of

  subroutine evaluate(name, nu, x, got, st)
    character(len=*), intent(in) :: name
    real(c_double), intent(in) :: nu, x
    real(c_double), intent(out) :: got
    integer, intent(out) :: st
    got = 0
    select case (trim(name))
    case ('bessel_j_nu'); call rm_bessel_j_nu(nu, x, got, st)
    case ('bessel_y_nu'); call rm_bessel_y_nu(nu, x, got, st)
    case ('bessel_i_nu'); call rm_bessel_i_nu(nu, x, got, st)
    case ('bessel_k_nu'); call rm_bessel_k_nu(nu, x, got, st)
    case ('bessel_i_nu_scaled'); call rm_bessel_i_nu_scaled(nu, x, got, st)
    case ('bessel_k_nu_scaled'); call rm_bessel_k_nu_scaled(nu, x, got, st)
    case default
      st = -1
    end select
  end subroutine evaluate

  subroutine replay_ik()
    integer :: unit, ios, col
    character(len=1024) :: line
    character(len=64) :: name, snu, sx, c1, c2, c3, c4
    real(c_double) :: nu, x, want, got, p, q
    logical :: ok
    integer :: st
    answered = 0
    unit = opened('bessel_real/ik.tsv')
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. line(1:8) == 'function') cycle
      read (line, *) name, snu, sx, c1, c2, c3, c4
      nu = value_of(snu, ok)
      x = value_of(sx, ok)
      if (trim(name) == 'bessel_ik_nu') then
        call rm_bessel_ik_nu(nu, x, p, q, st)
        if (st == 0) then
          call rm_bessel_i_nu(nu, x, got, st)
          call check(st == 0 .and. got == p, 'ik pair gives the single I')
          call rm_bessel_k_nu(nu, x, got, st)
          call check(st == 0 .and. got == q, 'ik pair gives the single K')
        end if
        cycle
      end if
      col = 1
      if (index(name, 'scaled') > 0) col = col + 2
      if (index(name, 'bessel_k') > 0) col = col + 1
      select case (col)
      case (1); want = value_of(c1, ok)
      case (2); want = value_of(c2, ok)
      case (3); want = value_of(c3, ok)
      case default; want = value_of(c4, ok)
      end select
      if (.not. ok) cycle
      call evaluate(name, nu, x, got, st)
      call check(st == 0, 'I or K row answers: '//trim(name)//' '//trim(snu)//' '//trim(sx))
      if (st == 0) then
        call check(near(got, want, 1.0e-13_c_double), 'I or K row value: '//trim(name)//' '//trim(snu)//' '//trim(sx))
        answered = answered + 1
      end if
    end do
    close (unit)
    call check(answered >= 800, 'at least 800 I and K values were compared')
  end subroutine replay_ik

  subroutine replay_jy()
    integer :: unit, ios, st
    character(len=1024) :: line
    character(len=64) :: name, snu, sx, sj, sy
    real(c_double) :: nu, x, want, got, p, q
    logical :: ok
    answered = 0
    refused = 0
    unit = opened('bessel_real/jy.tsv')
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. line(1:8) == 'function') cycle
      read (line, *) name, snu, sx, sj, sy
      nu = value_of(snu, ok)
      x = value_of(sx, ok)
      if (trim(name) == 'bessel_jy_nu') then
        call rm_bessel_jy_nu(nu, x, p, q, st)
        if (st == 0) then
          call rm_bessel_j_nu(nu, x, got, st)
          call check(st == 0 .and. got == p, 'jy pair gives the single J')
          call rm_bessel_y_nu(nu, x, got, st)
          call check(st == 0 .and. got == q, 'jy pair gives the single Y')
        end if
        cycle
      end if
      if (trim(name) == 'bessel_j_nu') then
        want = value_of(sj, ok)
      else
        want = value_of(sy, ok)
      end if
      call evaluate(name, nu, x, got, st)
      if (st == 0) then
        if (ok) then
          call check(near(got, want, bound_for(nu, x)), 'J or Y row value: '//trim(name)//' '//trim(snu)//' '//trim(sx))
          answered = answered + 1
        end if
      else
        call check(rm_error_kind(st) == rm_invalid_input .or. rm_error_kind(st) == rm_no_value, 'refusal is a status')
        refused = refused + 1
      end if
    end do
    close (unit)
    call check(answered >= 450, 'at least 450 J and Y values were compared')
    call check(refused >= 100, 'at least 100 refusals came as a status')
  end subroutine replay_jy

  subroutine replay_zeros()
    integer :: unit, ios, n, k, st
    character(len=1024) :: line
    character(len=64) :: name, sn, sk, sz
    real(c_double) :: want, got
    real(c_double), allocatable :: buf(:)
    logical :: ok
    answered = 0
    unit = opened('bessel_zeros/zeros.tsv')
    do
      read (unit, '(a)', iostat=ios) line
      if (ios /= 0) exit
      if (line(1:1) == '#' .or. line(1:8) == 'function') cycle
      read (line, *) name, sn, sk, sz
      read (sn, *) n
      read (sk, *) k
      want = value_of(sz, ok)
      select case (trim(name))
      case ('bessel_j_zeros')
        if (allocated(buf)) deallocate (buf)
        allocate (buf(k))
        call rm_bessel_j_zeros(n, buf, st)
        got = buf(k)
      case ('bessel_j_zero'); call rm_bessel_j_zero(n, k, got, st)
      case ('bessel_y_zero'); call rm_bessel_y_zero(n, k, got, st)
      case ('bessel_j_prime_zero'); call rm_bessel_j_prime_zero(n, k, got, st)
      case default; st = -1
      end select
      call check(st == 0, 'zero row answers: '//trim(name)//' '//trim(sn)//' '//trim(sk))
      if (st == 0) then
        call check(abs(got - want) <= 4 * epsilon(want) * want, 'zero row value: '//trim(name)//' '//trim(sn)//' '//trim(sk))
        answered = answered + 1
      end if
    end do
    close (unit)
    call check(answered >= 3000, 'at least 3000 zeros were compared')
  end subroutine replay_zeros

end program bessel_real
