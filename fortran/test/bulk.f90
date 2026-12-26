! Bulk call: the good rows equal the plain call, a bad row is marked, a column of length 1 is used for every row.
program bulk
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan, ieee_is_nan
  use ricemath_special
  implicit none
  real(c_double) :: x(4), p(4), v(4), plain
  integer(c_int32_t) :: s(4), single
  integer :: i, call_status, failures

  failures = 0
  x = [1.0_c_double, 2.5_c_double, ieee_value(1.0_c_double, ieee_quiet_nan), 4.0_c_double]

  ! Given one bad row, when the bulk call runs, then the good rows equal the plain call and the bad row is marked.
  call rm_call_array('ln_gamma', v, s, call_status, x)
  call check(call_status == 0, 'the call is accepted')
  do i = 1, 4
    if (i == 3) then
      call check(s(i) == 1 .and. ieee_is_nan(v(i)), 'bad row is marked')
    else
      call rm_ln_gamma(x(i), plain, single)
      call check(s(i) == 0 .and. transfer(v(i), 1_c_int64_t) == transfer(plain, 1_c_int64_t), 'good row equals plain call')
    end if
  end do

  ! Given a constant column, when the bulk call runs, then the length 1 column is used for every row.
  p = [0.5_c_double, 1.0_c_double, 2.0_c_double, 4.0_c_double]
  call rm_call_array('gamma_p', v, s, call_status, [2.5_c_double], p)
  call check(call_status == 0, 'constant column accepted')
  do i = 1, 4
    call rm_gamma_p(2.5_c_double, p(i), plain, single)
    call check(s(i) == 0 .and. transfer(v(i), 1_c_int64_t) == transfer(plain, 1_c_int64_t), 'constant column row equals plain call')
  end do

  ! Given a wrong call, when the bulk call runs, then call_status is 1.
  call rm_call_array('no_such_function', v, s, call_status, x)
  call check(call_status == 1, 'unknown function')
  call rm_call_array('ln_gamma', v, s, call_status, x, x)
  call check(call_status == 1, 'wrong number of columns')
  call rm_call_array('gamma_p', v, s, call_status, [1.0_c_double, 2.0_c_double], p)
  call check(call_status == 1, 'columns of other lengths')

  if (failures /= 0) stop 1
  print '(a)', 'bulk: ok'

contains

  subroutine check(ok, label)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: label
    if (.not. ok) then
      failures = failures + 1
      print '(a)', 'bulk: FAILED: '//label
    end if
  end subroutine check

end program bulk
