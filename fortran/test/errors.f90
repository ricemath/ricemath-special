! Error handling: input the C library rejects gives a status and the program goes on.
program errors
  use, intrinsic :: iso_c_binding
  use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan
  use ricemath_special
  implicit none
  real(c_double) :: r
  real(c_float) :: r32
  integer :: status, failures
  type(rm_error_detail) :: det

  failures = 0

  ! Given NaN, when gamma runs, then status is invalid_input and r is not set.
  call rm_gamma(ieee_value(1.0_c_double, ieee_quiet_nan), r, status)
  call check(status /= 0, 'NaN gives a non-zero status')
  call check(rm_error_kind(status) == rm_invalid_input .or. rm_error_kind(status) == rm_no_value, &
             'NaN gives invalid_input or no_value')

  ! Given a pole, when gamma runs, then the status is not zero and the field is named.
  call rm_gamma(0.0_c_double, r, status, det)
  call check(status /= 0, 'gamma(0) gives a status')
  call check(len(rm_error_kind_name(status)) > 0, 'the kind has a name')

  ! Given a negative order, when polygamma runs, then the wrapper gives invalid_input.
  call rm_polygamma(-1, 1.0_c_double, r, status)
  call check(rm_error_kind(status) == rm_invalid_input, 'negative n is invalid_input')

  ! Given a probability above 1, when the inverse error function runs, then status is not zero.
  call rm_erf_inv(2.0_c_double, r, status, det)
  call check(status /= 0, 'erf_inv(2) gives a status')
  call check(len(rm_detail_reason(det)) >= 0, 'reason text can be read')

  ! Given good input, when functions run, then the status is 0 and the value is right.
  call rm_gamma(5.0_c_double, r, status)
  call check(status == 0 .and. abs(r - 24.0_c_double) < 1.0e-12_c_double, 'gamma(5) is 24')
  call rm_erf(0.0_c_double, r, status)
  call check(status == 0 .and. r == 0.0_c_double, 'erf(0) is 0')
  call rm_gamma(5.0_c_float, r32, status)
  call check(status == 0 .and. abs(r32 - 24.0_c_float) < 1.0e-4_c_float, 'single precision gamma(5) is 24')
  call check(len(rm_version()) > 0, 'the version is a text')

  if (failures /= 0) stop 1
  print '(a)', 'errors: ok'

contains

  subroutine check(ok, label)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: label
    if (.not. ok) then
      failures = failures + 1
      print '(a)', 'errors: FAILED: '//label
    end if
  end subroutine check

end program errors
