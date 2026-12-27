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

  call statistics_rows()

  if (failures /= 0) stop 1
  print '(a)', 'bulk: ok'

contains

  logical function near(a, b, tol)
    real(c_double), intent(in) :: a, b, tol
    near = abs(a - b) <= tol * max(1.0_c_double, abs(b))
  end function near

  ! The rows of BULK-4: each statistics part against a second pass over the stored results of the
  ! plain call; the plain call is kept; two chunks joined by the merge equal the whole.
  subroutine statistics_rows()
    integer, parameter :: n = 500, cut = 217
    real(c_double) :: xs(n), plain_v(n), stat_v(n), good(n), mean, sd, lo
    integer(c_int32_t) :: plain_s(n), stat_s(n), ids(n)
    integer(c_int64_t) :: below, above, nb
    type(rm_bulk_stats) :: whole, part1, part2
    type(rm_summary_values) :: sv, jv
    integer :: i, ng, code, k, g, counts(8)

    do i = 1, n
      xs(i) = real(i - 1, c_double) * 0.004_c_double - 2.0_c_double
      if (mod(i - 1, 7) == 3) xs(i) = ieee_value(1.0_c_double, ieee_quiet_nan)
      ids(i) = int(mod(i - 1, 3), c_int32_t)
    end do
    call rm_call_array('erf', plain_v, plain_s, code, xs)
    ng = 0
    do i = 1, n
      if (plain_s(i) == 0) then
        ng = ng + 1
        good(ng) = plain_v(i)
      end if
    end do
    mean = sum(good(1:ng)) / real(ng, c_double)
    sd = sqrt(sum((good(1:ng) - mean)**2) / real(ng - 1, c_double))

    ! Given the rows of BULK-4, when statistics are asked for, then the named fields equal a second pass.
    call rm_bulk_stats_init(whole, limits=[0.0_c_double, 0.5_c_double], bins=8, low=-1.0_c_double, &
                            high=1.0_c_double, groups=3)
    call rm_call_array('erf', stat_v, stat_s, code, xs, stats=whole, group_ids=ids)
    call check(code == 0, 'statistics call accepted')
    call check(all(stat_s == plain_s), 'statistics call keeps the status')
    call check(all(transfer(stat_v, plain_s) == transfer(plain_v, plain_s)), 'statistics call keeps the values')
    call rm_summary_get(whole%summary, sv, code)
    call check(code == 0, 'summary read')
    call check(sv%count == ng .and. sv%failed == n - ng, 'summary counts')
    call check(near(sv%mean, mean, 1.0e-13_c_double), 'summary mean')
    call check(near(sv%std_dev, sd, 1.0e-12_c_double), 'summary std_dev')
    call check(sv%min == minval(good(1:ng)) .and. sv%max == maxval(good(1:ng)), 'summary limits of the values')
    call check(plain_v(sv%min_row + 1) == sv%min .and. plain_v(sv%max_row + 1) == sv%max, 'rows of the extremes')
    do k = 1, 2
      lo = whole%limits(k)%limit
      call check(whole%limits(k)%below == count(good(1:ng) < lo), 'limit below')
      call check(whole%limits(k)%at_or_above == count(good(1:ng) >= lo), 'limit at or above')
    end do
    below = count(good(1:ng) < -1.0_c_double)
    above = count(good(1:ng) >= 1.0_c_double)
    call check(whole%hist_below == below .and. whole%hist_above == above, 'histogram outside counts')
    nb = sum(whole%bin_counts) + whole%hist_below + whole%hist_above
    call check(nb == ng, 'histogram holds every good row')
    counts = 0
    do i = 1, ng
      if (good(i) >= -1.0_c_double .and. good(i) < 1.0_c_double) then
        k = min(8, int((good(i) + 1.0_c_double) / 2.0_c_double * 8.0_c_double) + 1)
        counts(k) = counts(k) + 1
      end if
    end do
    call check(all(whole%bin_counts(1:7) == counts(1:7)), 'histogram bins')
    do g = 1, 3
      call rm_summary_get(whole%groups(g), jv, code)
      call check(jv%count == count(plain_s == 0 .and. ids == g - 1), 'group count')
    end do

    ! Given two chunks with the first row of each, when the merge joins them, then the result equals the whole.
    call rm_bulk_stats_init(part1, limits=[0.0_c_double, 0.5_c_double], bins=8, low=-1.0_c_double, &
                            high=1.0_c_double, groups=3)
    call rm_bulk_stats_init(part2, limits=[0.0_c_double, 0.5_c_double], bins=8, low=-1.0_c_double, &
                            high=1.0_c_double, groups=3)
    call rm_call_array('erf', stat_v(1:cut), stat_s(1:cut), code, xs(1:cut), stats=part1, &
                       first_row=0_c_int64_t, group_ids=ids)
    call check(code == 0, 'first chunk')
    call rm_call_array('erf', stat_v(cut + 1:n), stat_s(cut + 1:n), code, xs(cut + 1:n), stats=part2, &
                       first_row=int(cut, c_int64_t), group_ids=ids)
    call check(code == 0, 'second chunk')
    call rm_bulk_stats_merge(part1, part2, code)
    call check(code == 0, 'merge accepted')
    call rm_summary_get(part1%summary, jv, code)
    call check(jv%count == sv%count .and. jv%failed == sv%failed, 'merged counts')
    call check(near(jv%mean, sv%mean, 1.0e-13_c_double) .and. near(jv%std_dev, sv%std_dev, 1.0e-12_c_double), &
               'merged mean and deviation')
    call check(jv%min_row == sv%min_row .and. jv%max_row == sv%max_row, 'merged rows of the extremes')
    call check(all(part1%bin_counts == whole%bin_counts), 'merged bins')
    call check(part1%hist_below == whole%hist_below .and. part1%hist_above == whole%hist_above, 'merged outside counts')
    call check(all(part1%limits%below == whole%limits%below), 'merged limits')

    ! Given a bad group number, when the call runs, then call_status is 1; options of other shapes do not merge.
    ids(1) = 7_c_int32_t
    call rm_bulk_stats_init(part2, groups=3)
    call rm_call_array('erf', stat_v, stat_s, code, xs, stats=part2, group_ids=ids)
    call check(code == 1, 'bad group number')
    call rm_bulk_stats_init(part2, limits=[0.0_c_double])
    call rm_bulk_stats_merge(part1, part2, code)
    call check(code /= 0, 'different options do not merge')
  end subroutine statistics_rows

  subroutine check(ok, label)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: label
    if (.not. ok) then
      failures = failures + 1
      print '(a)', 'bulk: FAILED: '//label
    end if
  end subroutine check

end program bulk
