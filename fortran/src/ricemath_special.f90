! Fortran interface to the ricemath-special C library (iso_c_binding).
! Each function is a generic subroutine: call rm_gamma(x, result, status).
! The status is 0 on success. Any other status is a code: see rm_error_kind.
module ricemath_special
  use, intrinsic :: iso_c_binding
  implicit none
  private

  integer, parameter, public :: rm_ok = 0
  integer, parameter, public :: rm_invalid_input = 1
  integer, parameter, public :: rm_no_value = 2
  integer, parameter, public :: rm_no_convergence = 3
  integer, parameter, public :: rm_null_pointer = 4
  integer, parameter, public :: rm_panic = 5
  integer, parameter, public :: rm_unknown_error = 6

  !> Detail of an error. The layout is that of the C struct.
  type, bind(c), public :: rm_error_detail
    integer(c_int32_t) :: code
    integer(c_int32_t) :: set
    integer(c_int64_t) :: expected
    integer(c_int64_t) :: found
    integer(c_int64_t) :: index
    real(c_double) :: expected_value
    real(c_double) :: found_value
    character(kind=c_char) :: field(32)
    character(kind=c_char) :: reason(128)
  end type rm_error_detail

  public :: rm_error_kind, rm_error_kind_name, rm_version, rm_detail_field, rm_detail_reason

  ! Uncertain calls: one measured number (value, std_dev) for each input.
  ! The plain calls above do not use these types and do not change.
  integer, parameter, public :: rm_invalid_correlation = 7
  integer, parameter, public :: rm_unavailable = 8
  integer, parameter, public :: rm_note_none = 0
  integer, parameter, public :: rm_note_near_limit = 1
  integer, parameter, public :: rm_note_unavailable = 2

  !> A measured number: the nominal value and its standard deviation (0 is exact).
  type, public :: measured
    real(c_double) :: value = 0
    real(c_double) :: std_dev = 0
  end type measured

  !> The result of an uncertain call. gradient(1:n_inputs) holds the partial
  !> derivatives of the value in input order. note_kind is rm_note_none,
  !> rm_note_near_limit or rm_note_unavailable; read the text with rm_note_text.
  type, public :: measured_result
    real(c_double) :: value = 0
    real(c_double) :: std_dev = 0
    real(c_double) :: gradient(3) = 0
    integer :: n_inputs = 0
    integer :: note_kind = 0
    character(len=16) :: note_input = ''
  end type measured_result

  type, bind(c) :: c_measured
    real(c_double) :: value
    real(c_double) :: std_dev
  end type c_measured

  type, bind(c) :: c_measured_out
    real(c_double) :: value
    real(c_double) :: std_dev
    integer(c_int32_t) :: note
  end type c_measured_out

  !> The state of one running summary. The layout is that of rm_special_summary.
  type, bind(c), public :: rm_summary
    integer(c_int64_t) :: state(10)
  end type rm_summary

  !> The numbers of one summary (named fields). mean is NaN when count is 0, std_dev when count is below 2.
  type, bind(c), public :: rm_summary_values
    integer(c_int64_t) :: count
    integer(c_int64_t) :: failed
    real(c_double) :: mean
    real(c_double) :: std_dev
    integer(c_int64_t) :: min_row
    real(c_double) :: min
    integer(c_int64_t) :: max_row
    real(c_double) :: max
  end type rm_summary_values

  !> The counts on each side of one limit.
  type, bind(c), public :: rm_limit_count
    real(c_double) :: limit
    integer(c_int64_t) :: below
    integer(c_int64_t) :: at_or_above
  end type rm_limit_count

  !> The statistics of bulk calls. Set it with rm_bulk_stats_init, give it to rm_call_array, read the
  !> summaries with rm_summary_get. The numbers are made in the C library.
  type, public :: rm_bulk_stats
    type(rm_summary) :: summary
    type(rm_limit_count), allocatable :: limits(:)
    integer(c_int64_t), allocatable :: bin_counts(:)
    real(c_double) :: hist_low = 0
    real(c_double) :: hist_high = 0
    integer(c_int64_t) :: hist_below = 0
    integer(c_int64_t) :: hist_above = 0
    type(rm_summary), allocatable :: groups(:)
  end type rm_bulk_stats

  ! The layout of rm_special_bulk_stats.
  type, bind(c) :: c_bulk_stats
    integer(c_size_t) :: size
    type(c_ptr) :: summary
    integer(c_size_t) :: n_limits
    type(c_ptr) :: limits
    integer(c_size_t) :: n_bins
    real(c_double) :: hist_low
    real(c_double) :: hist_high
    type(c_ptr) :: bin_counts
    integer(c_int64_t) :: hist_below
    integer(c_int64_t) :: hist_above
    integer(c_size_t) :: n_groups
    type(c_ptr) :: groups
    integer(c_size_t) :: n_group_ids
    type(c_ptr) :: group_ids
  end type c_bulk_stats

  public :: rm_note_text
  ! Bulk call: one call into the C library for a whole column.
  public :: rm_call_array
  ! Bulk statistics: set, read and join.
  public :: rm_bulk_stats_init, rm_bulk_stats_merge, rm_summary_get

  interface
    function c_error_kind(code) bind(c, name='rm_special_error_kind') result(kind)
      import :: c_int32_t
      integer(c_int32_t), value :: code
      integer(c_int32_t) :: kind
    end function c_error_kind
    function c_error_kind_name(code) bind(c, name='rm_special_error_kind_name') result(p)
      import :: c_int32_t, c_ptr
      integer(c_int32_t), value :: code
      type(c_ptr) :: p
    end function c_error_kind_name
    function c_version() bind(c, name='rm_special_version') result(p)
      import :: c_ptr
      type(c_ptr) :: p
    end function c_version

    function c_gamma(x, out, detail) bind(c, name='rm_special_gamma') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_gamma
    function c_gamma_f32(x, out, detail) bind(c, name='rm_special_gamma_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_gamma_f32
    function c_ln_gamma(x, out, detail) bind(c, name='rm_special_ln_gamma') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_ln_gamma
    function c_ln_gamma_f32(x, out, detail) bind(c, name='rm_special_ln_gamma_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_ln_gamma_f32
    function c_gamma_sign(x, out, detail) bind(c, name='rm_special_gamma_sign') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_gamma_sign
    function c_gamma_sign_f32(x, out, detail) bind(c, name='rm_special_gamma_sign_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_gamma_sign_f32
    function c_digamma(x, out, detail) bind(c, name='rm_special_digamma') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_digamma
    function c_digamma_f32(x, out, detail) bind(c, name='rm_special_digamma_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_digamma_f32
    function c_trigamma(x, out, detail) bind(c, name='rm_special_trigamma') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_trigamma
    function c_trigamma_f32(x, out, detail) bind(c, name='rm_special_trigamma_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_trigamma_f32
    function c_erf(x, out, detail) bind(c, name='rm_special_erf') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_erf
    function c_erf_f32(x, out, detail) bind(c, name='rm_special_erf_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_erf_f32
    function c_erfc(x, out, detail) bind(c, name='rm_special_erfc') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_erfc
    function c_erfc_f32(x, out, detail) bind(c, name='rm_special_erfc_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_erfc_f32
    function c_erfcx(x, out, detail) bind(c, name='rm_special_erfcx') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_erfcx
    function c_erfcx_f32(x, out, detail) bind(c, name='rm_special_erfcx_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_erfcx_f32
    function c_dawson(x, out, detail) bind(c, name='rm_special_dawson') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_dawson
    function c_dawson_f32(x, out, detail) bind(c, name='rm_special_dawson_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_dawson_f32
    function c_erf_inv(p, out, detail) bind(c, name='rm_special_erf_inv') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: p
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_erf_inv
    function c_erf_inv_f32(p, out, detail) bind(c, name='rm_special_erf_inv_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: p
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_erf_inv_f32
    function c_erfc_inv(q, out, detail) bind(c, name='rm_special_erfc_inv') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: q
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_erfc_inv
    function c_erfc_inv_f32(q, out, detail) bind(c, name='rm_special_erfc_inv_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: q
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_erfc_inv_f32
    function c_beta(a, b, out, detail) bind(c, name='rm_special_beta') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: a
      real(c_double), value :: b
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_beta
    function c_beta_f32(a, b, out, detail) bind(c, name='rm_special_beta_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: a
      real(c_float), value :: b
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_beta_f32
    function c_ln_beta(a, b, out, detail) bind(c, name='rm_special_ln_beta') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: a
      real(c_double), value :: b
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_ln_beta
    function c_ln_beta_f32(a, b, out, detail) bind(c, name='rm_special_ln_beta_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: a
      real(c_float), value :: b
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_ln_beta_f32
    function c_gamma_ratio(a, b, out, detail) bind(c, name='rm_special_gamma_ratio') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: a
      real(c_double), value :: b
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_gamma_ratio
    function c_gamma_ratio_f32(a, b, out, detail) bind(c, name='rm_special_gamma_ratio_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: a
      real(c_float), value :: b
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_gamma_ratio_f32
    function c_pochhammer(x, n, out, detail) bind(c, name='rm_special_pochhammer') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), value :: n
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_pochhammer
    function c_pochhammer_f32(x, n, out, detail) bind(c, name='rm_special_pochhammer_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), value :: n
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_pochhammer_f32
    function c_gamma_p(a, x, out, detail) bind(c, name='rm_special_gamma_p') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: a
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_gamma_p
    function c_gamma_p_f32(a, x, out, detail) bind(c, name='rm_special_gamma_p_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: a
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_gamma_p_f32
    function c_gamma_q(a, x, out, detail) bind(c, name='rm_special_gamma_q') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: a
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_gamma_q
    function c_gamma_q_f32(a, x, out, detail) bind(c, name='rm_special_gamma_q_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: a
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_gamma_q_f32
    function c_gamma_p_inv(a, p, out, detail) bind(c, name='rm_special_gamma_p_inv') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: a
      real(c_double), value :: p
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_gamma_p_inv
    function c_gamma_p_inv_f32(a, p, out, detail) bind(c, name='rm_special_gamma_p_inv_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: a
      real(c_float), value :: p
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_gamma_p_inv_f32
    function c_gamma_q_inv(a, q, out, detail) bind(c, name='rm_special_gamma_q_inv') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: a
      real(c_double), value :: q
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_gamma_q_inv
    function c_gamma_q_inv_f32(a, q, out, detail) bind(c, name='rm_special_gamma_q_inv_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: a
      real(c_float), value :: q
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_gamma_q_inv_f32
    function c_beta_inc(a, b, x, out, detail) bind(c, name='rm_special_beta_inc') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: a
      real(c_double), value :: b
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_beta_inc
    function c_beta_inc_f32(a, b, x, out, detail) bind(c, name='rm_special_beta_inc_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: a
      real(c_float), value :: b
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_beta_inc_f32
    function c_beta_inc_inv(a, b, p, out, detail) bind(c, name='rm_special_beta_inc_inv') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: a
      real(c_double), value :: b
      real(c_double), value :: p
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_beta_inc_inv
    function c_beta_inc_inv_f32(a, b, p, out, detail) bind(c, name='rm_special_beta_inc_inv_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: a
      real(c_float), value :: b
      real(c_float), value :: p
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_beta_inc_inv_f32
    function c_erfi(x, out, detail) bind(c, name='rm_special_erfi') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_erfi
    function c_erfi_f32(x, out, detail) bind(c, name='rm_special_erfi_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_erfi_f32
    function c_ln_erfc(x, out, detail) bind(c, name='rm_special_ln_erfc') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_ln_erfc
    function c_ln_erfc_f32(x, out, detail) bind(c, name='rm_special_ln_erfc_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_ln_erfc_f32
    function c_normal_cdf(x, out, detail) bind(c, name='rm_special_normal_cdf') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_normal_cdf
    function c_normal_cdf_f32(x, out, detail) bind(c, name='rm_special_normal_cdf_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_normal_cdf_f32
    function c_ln_normal_cdf(x, out, detail) bind(c, name='rm_special_ln_normal_cdf') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_ln_normal_cdf
    function c_ln_normal_cdf_f32(x, out, detail) bind(c, name='rm_special_ln_normal_cdf_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_ln_normal_cdf_f32
    function c_normal_quantile(p, out, detail) bind(c, name='rm_special_normal_quantile') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: p
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_normal_quantile
    function c_normal_quantile_f32(p, out, detail) bind(c, name='rm_special_normal_quantile_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: p
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_normal_quantile_f32
    function c_normal_quantile_upper(q, out, detail) bind(c, name='rm_special_normal_quantile_upper') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: q
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_normal_quantile_upper
    function c_normal_quantile_upper_f32(q, out, detail) bind(c, name='rm_special_normal_quantile_upper_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: q
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_normal_quantile_upper_f32
    function c_ln_normal_quantile(ln_p, out, detail) bind(c, name='rm_special_ln_normal_quantile') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: ln_p
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_ln_normal_quantile
    function c_ln_normal_quantile_f32(ln_p, out, detail) bind(c, name='rm_special_ln_normal_quantile_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: ln_p
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_ln_normal_quantile_f32
    function c_binomial(n, k, out, detail) bind(c, name='rm_special_binomial') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: n
      real(c_double), value :: k
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_binomial
    function c_binomial_f32(n, k, out, detail) bind(c, name='rm_special_binomial_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: n
      real(c_float), value :: k
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_binomial_f32
    function c_ln_binomial(n, k, out, detail) bind(c, name='rm_special_ln_binomial') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: n
      real(c_double), value :: k
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_ln_binomial
    function c_ln_binomial_f32(n, k, out, detail) bind(c, name='rm_special_ln_binomial_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: n
      real(c_float), value :: k
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_ln_binomial_f32
    function c_ln_pochhammer(x, n, out, detail) bind(c, name='rm_special_ln_pochhammer') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), value :: n
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_ln_pochhammer
    function c_ln_pochhammer_f32(x, n, out, detail) bind(c, name='rm_special_ln_pochhammer_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), value :: n
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_ln_pochhammer_f32
    function c_beta_inc_c(a, b, x, out, detail) bind(c, name='rm_special_beta_inc_c') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: a
      real(c_double), value :: b
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_beta_inc_c
    function c_beta_inc_c_f32(a, b, x, out, detail) bind(c, name='rm_special_beta_inc_c_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: a
      real(c_float), value :: b
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_beta_inc_c_f32
    function c_student_t_cdf(df, t, out, detail) bind(c, name='rm_special_student_t_cdf') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: df
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_student_t_cdf
    function c_student_t_cdf_f32(df, t, out, detail) bind(c, name='rm_special_student_t_cdf_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: df
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_student_t_cdf_f32
    function c_f_cdf(d1, d2, x, out, detail) bind(c, name='rm_special_f_cdf') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: d1
      real(c_double), value :: d2
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_f_cdf
    function c_f_cdf_f32(d1, d2, x, out, detail) bind(c, name='rm_special_f_cdf_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: d1
      real(c_float), value :: d2
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_f_cdf_f32
    function c_f_sf(d1, d2, x, out, detail) bind(c, name='rm_special_f_sf') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: d1
      real(c_double), value :: d2
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_f_sf
    function c_f_sf_f32(d1, d2, x, out, detail) bind(c, name='rm_special_f_sf_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: d1
      real(c_float), value :: d2
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_f_sf_f32
    function c_binomial_cdf(k, n, p, out, detail) bind(c, name='rm_special_binomial_cdf') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: k
      real(c_double), value :: n
      real(c_double), value :: p
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_binomial_cdf
    function c_binomial_cdf_f32(k, n, p, out, detail) bind(c, name='rm_special_binomial_cdf_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: k
      real(c_float), value :: n
      real(c_float), value :: p
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_binomial_cdf_f32
    function c_chi2_cdf(x, k, out, detail) bind(c, name='rm_special_chi2_cdf') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), value :: k
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_chi2_cdf
    function c_chi2_cdf_f32(x, k, out, detail) bind(c, name='rm_special_chi2_cdf_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), value :: k
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_chi2_cdf_f32
    function c_chi2_sf(x, k, out, detail) bind(c, name='rm_special_chi2_sf') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), value :: k
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_chi2_sf
    function c_chi2_sf_f32(x, k, out, detail) bind(c, name='rm_special_chi2_sf_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), value :: k
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_chi2_sf_f32
    function c_chi_square_quantile(p, k, out, detail) bind(c, name='rm_special_chi_square_quantile') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: p
      real(c_double), value :: k
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_chi_square_quantile
    function c_chi_square_quantile_f32(p, k, out, detail) bind(c, name='rm_special_chi_square_quantile_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: p
      real(c_float), value :: k
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_chi_square_quantile_f32
    function c_chi_square_quantile_upper(q, k, out, detail) bind(c, name='rm_special_chi_square_quantile_upper') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: q
      real(c_double), value :: k
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_chi_square_quantile_upper
    function c_chi_square_quantile_upper_f32(q, k, out, detail) bind(c, name='rm_special_chi_square_quantile_upper_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: q
      real(c_float), value :: k
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_chi_square_quantile_upper_f32
    function c_poisson_cdf(k, mean, out, detail) bind(c, name='rm_special_poisson_cdf') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: k
      real(c_double), value :: mean
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_poisson_cdf
    function c_poisson_cdf_f32(k, mean, out, detail) bind(c, name='rm_special_poisson_cdf_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: k
      real(c_float), value :: mean
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_poisson_cdf_f32
    function c_poisson_sf(k, mean, out, detail) bind(c, name='rm_special_poisson_sf') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: k
      real(c_double), value :: mean
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_poisson_sf
    function c_poisson_sf_f32(k, mean, out, detail) bind(c, name='rm_special_poisson_sf_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: k
      real(c_float), value :: mean
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_poisson_sf_f32
    function c_student_t_sf(t, df, out, detail) bind(c, name='rm_special_student_t_sf') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: t
      real(c_double), value :: df
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_student_t_sf
    function c_student_t_sf_f32(t, df, out, detail) bind(c, name='rm_special_student_t_sf_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: t
      real(c_float), value :: df
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_student_t_sf_f32
    function c_student_t_ppf(p, df, out, detail) bind(c, name='rm_special_student_t_ppf') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: p
      real(c_double), value :: df
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_student_t_ppf
    function c_student_t_ppf_f32(p, df, out, detail) bind(c, name='rm_special_student_t_ppf_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: p
      real(c_float), value :: df
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_student_t_ppf_f32
    function c_student_t_two_sided_quantile(confidence, df, out, detail) bind(c, name='rm_special_student_t_two_sided_quantile') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: confidence
      real(c_double), value :: df
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_student_t_two_sided_quantile
    function c_student_t_two_sided_quantile_f32(confidence, df, out, detail) bind(c, name='rm_special_student_t_two_sided_quantile_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: confidence
      real(c_float), value :: df
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_student_t_two_sided_quantile_f32
    function c_gamma_dist_cdf(x, shape, scale, out, detail) bind(c, name='rm_special_gamma_dist_cdf') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), value :: shape
      real(c_double), value :: scale
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_gamma_dist_cdf
    function c_gamma_dist_cdf_f32(x, shape, scale, out, detail) bind(c, name='rm_special_gamma_dist_cdf_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), value :: shape
      real(c_float), value :: scale
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_gamma_dist_cdf_f32
    function c_gamma_dist_sf(x, shape, scale, out, detail) bind(c, name='rm_special_gamma_dist_sf') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), value :: shape
      real(c_double), value :: scale
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_gamma_dist_sf
    function c_gamma_dist_sf_f32(x, shape, scale, out, detail) bind(c, name='rm_special_gamma_dist_sf_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), value :: shape
      real(c_float), value :: scale
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_gamma_dist_sf_f32
    function c_gamma_dist_quantile(p, shape, scale, out, detail) bind(c, name='rm_special_gamma_dist_quantile') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: p
      real(c_double), value :: shape
      real(c_double), value :: scale
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_gamma_dist_quantile
    function c_gamma_dist_quantile_f32(p, shape, scale, out, detail) bind(c, name='rm_special_gamma_dist_quantile_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: p
      real(c_float), value :: shape
      real(c_float), value :: scale
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_gamma_dist_quantile_f32
    function c_f_quantile(p, d1, d2, out, detail) bind(c, name='rm_special_f_quantile') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: p
      real(c_double), value :: d1
      real(c_double), value :: d2
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_f_quantile
    function c_f_quantile_f32(p, d1, d2, out, detail) bind(c, name='rm_special_f_quantile_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: p
      real(c_float), value :: d1
      real(c_float), value :: d2
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_f_quantile_f32
    function c_f_quantile_upper(q, d1, d2, out, detail) bind(c, name='rm_special_f_quantile_upper') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: q
      real(c_double), value :: d1
      real(c_double), value :: d2
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_f_quantile_upper
    function c_f_quantile_upper_f32(q, d1, d2, out, detail) bind(c, name='rm_special_f_quantile_upper_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: q
      real(c_float), value :: d1
      real(c_float), value :: d2
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_f_quantile_upper_f32
    function c_binomial_sf(k, n, p, out, detail) bind(c, name='rm_special_binomial_sf') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: k
      real(c_double), value :: n
      real(c_double), value :: p
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_binomial_sf
    function c_binomial_sf_f32(k, n, p, out, detail) bind(c, name='rm_special_binomial_sf_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: k
      real(c_float), value :: n
      real(c_float), value :: p
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_binomial_sf_f32
    function c_neg_binomial_cdf(k, r, p, out, detail) bind(c, name='rm_special_neg_binomial_cdf') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: k
      real(c_double), value :: r
      real(c_double), value :: p
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_neg_binomial_cdf
    function c_neg_binomial_cdf_f32(k, r, p, out, detail) bind(c, name='rm_special_neg_binomial_cdf_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: k
      real(c_float), value :: r
      real(c_float), value :: p
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_neg_binomial_cdf_f32
    function c_expint_en(n, x, out, detail) bind(c, name='rm_special_expint_en') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      integer(c_int32_t), value :: n
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_expint_en
    function c_expint_en_f32(n, x, out, detail) bind(c, name='rm_special_expint_en_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      integer(c_int32_t), value :: n
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_expint_en_f32
    function c_expint_e1(x, out, detail) bind(c, name='rm_special_expint_e1') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_expint_e1
    function c_expint_e1_f32(x, out, detail) bind(c, name='rm_special_expint_e1_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_expint_e1_f32
    function c_polygamma(n, x, out, detail) bind(c, name='rm_special_polygamma') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      integer(c_int32_t), value :: n
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_polygamma
    function c_polygamma_f32(n, x, out, detail) bind(c, name='rm_special_polygamma_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      integer(c_int32_t), value :: n
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_polygamma_f32
    function c_hurwitz_zeta(s, q, out, detail) bind(c, name='rm_special_hurwitz_zeta') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: s
      real(c_double), value :: q
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_hurwitz_zeta
    function c_hurwitz_zeta_f32(s, q, out, detail) bind(c, name='rm_special_hurwitz_zeta_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: s
      real(c_float), value :: q
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_hurwitz_zeta_f32
    function c_zeta(s, out, detail) bind(c, name='rm_special_zeta') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: s
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_zeta
    function c_zeta_f32(s, out, detail) bind(c, name='rm_special_zeta_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: s
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_zeta_f32
    function c_zetac(s, out, detail) bind(c, name='rm_special_zetac') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: s
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_zetac
    function c_zetac_f32(s, out, detail) bind(c, name='rm_special_zetac_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: s
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_zetac_f32
    function c_dilog(x, out, detail) bind(c, name='rm_special_dilog') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_dilog
    function c_dilog_f32(x, out, detail) bind(c, name='rm_special_dilog_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_dilog_f32
    function c_dirichlet_eta(s, out, detail) bind(c, name='rm_special_dirichlet_eta') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: s
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_dirichlet_eta
    function c_dirichlet_eta_f32(s, out, detail) bind(c, name='rm_special_dirichlet_eta_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: s
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_dirichlet_eta_f32
    function c_struve_h0(x, out, detail) bind(c, name='rm_special_struve_h0') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_struve_h0
    function c_struve_h0_f32(x, out, detail) bind(c, name='rm_special_struve_h0_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_struve_h0_f32
    function c_struve_h1(x, out, detail) bind(c, name='rm_special_struve_h1') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_struve_h1
    function c_struve_h1_f32(x, out, detail) bind(c, name='rm_special_struve_h1_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_struve_h1_f32
    function c_struve_l0(x, out, detail) bind(c, name='rm_special_struve_l0') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_struve_l0
    function c_struve_l0_f32(x, out, detail) bind(c, name='rm_special_struve_l0_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_struve_l0_f32
    function c_struve_l1(x, out, detail) bind(c, name='rm_special_struve_l1') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_struve_l1
    function c_struve_l1_f32(x, out, detail) bind(c, name='rm_special_struve_l1_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_struve_l1_f32
    function c_bessel_j_nu(nu, x, out, detail) bind(c, name='rm_special_bessel_j_nu') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: nu, x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_j_nu
    function c_bessel_j_nu_f32(nu, x, out, detail) bind(c, name='rm_special_bessel_j_nu_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: nu, x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_j_nu_f32
    function c_bessel_y_nu(nu, x, out, detail) bind(c, name='rm_special_bessel_y_nu') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: nu, x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_y_nu
    function c_bessel_y_nu_f32(nu, x, out, detail) bind(c, name='rm_special_bessel_y_nu_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: nu, x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_y_nu_f32
    function c_bessel_i_nu(nu, x, out, detail) bind(c, name='rm_special_bessel_i_nu') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: nu, x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_i_nu
    function c_bessel_i_nu_f32(nu, x, out, detail) bind(c, name='rm_special_bessel_i_nu_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: nu, x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_i_nu_f32
    function c_bessel_k_nu(nu, x, out, detail) bind(c, name='rm_special_bessel_k_nu') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: nu, x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_k_nu
    function c_bessel_k_nu_f32(nu, x, out, detail) bind(c, name='rm_special_bessel_k_nu_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: nu, x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_k_nu_f32
    function c_bessel_i_nu_scaled(nu, x, out, detail) bind(c, name='rm_special_bessel_i_nu_scaled') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: nu, x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_i_nu_scaled
    function c_bessel_i_nu_scaled_f32(nu, x, out, detail) bind(c, name='rm_special_bessel_i_nu_scaled_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: nu, x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_i_nu_scaled_f32
    function c_bessel_k_nu_scaled(nu, x, out, detail) bind(c, name='rm_special_bessel_k_nu_scaled') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: nu, x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_k_nu_scaled
    function c_bessel_k_nu_scaled_f32(nu, x, out, detail) bind(c, name='rm_special_bessel_k_nu_scaled_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: nu, x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_k_nu_scaled_f32
    function c_bessel_jy_nu(nu, x, out_a, out_b, detail) bind(c, name='rm_special_bessel_jy_nu') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: nu, x
      real(c_double), intent(out) :: out_a, out_b
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_jy_nu
    function c_bessel_jy_nu_f32(nu, x, out_a, out_b, detail) bind(c, name='rm_special_bessel_jy_nu_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: nu, x
      real(c_float), intent(out) :: out_a, out_b
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_jy_nu_f32
    function c_bessel_ik_nu(nu, x, out_a, out_b, detail) bind(c, name='rm_special_bessel_ik_nu') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: nu, x
      real(c_double), intent(out) :: out_a, out_b
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_ik_nu
    function c_bessel_ik_nu_f32(nu, x, out_a, out_b, detail) bind(c, name='rm_special_bessel_ik_nu_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: nu, x
      real(c_float), intent(out) :: out_a, out_b
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_ik_nu_f32
    function c_bessel_j_zero(n, k, out, detail) bind(c, name='rm_special_bessel_j_zero') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      integer(c_int32_t), value :: n, k
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_j_zero
    function c_bessel_j_zero_f32(n, k, out, detail) bind(c, name='rm_special_bessel_j_zero_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      integer(c_int32_t), value :: n, k
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_j_zero_f32
    function c_bessel_y_zero(n, k, out, detail) bind(c, name='rm_special_bessel_y_zero') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      integer(c_int32_t), value :: n, k
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_y_zero
    function c_bessel_y_zero_f32(n, k, out, detail) bind(c, name='rm_special_bessel_y_zero_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      integer(c_int32_t), value :: n, k
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_y_zero_f32
    function c_bessel_j_prime_zero(n, k, out, detail) bind(c, name='rm_special_bessel_j_prime_zero') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      integer(c_int32_t), value :: n, k
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_j_prime_zero
    function c_bessel_j_prime_zero_f32(n, k, out, detail) bind(c, name='rm_special_bessel_j_prime_zero_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      integer(c_int32_t), value :: n, k
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_j_prime_zero_f32
    function c_bessel_j_zeros(n, out, len, detail) bind(c, name='rm_special_bessel_j_zeros') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      integer(c_int32_t), value :: n
      real(c_double), intent(out) :: out(*)
      integer(c_int64_t), value :: len
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_j_zeros
    function c_bessel_j_zeros_f32(n, out, len, detail) bind(c, name='rm_special_bessel_j_zeros_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      integer(c_int32_t), value :: n
      real(c_float), intent(out) :: out(*)
      integer(c_int64_t), value :: len
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_j_zeros_f32
    function c_airy_ai(x, out, detail) bind(c, name='rm_special_airy_ai') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_airy_ai
    function c_airy_ai_f32(x, out, detail) bind(c, name='rm_special_airy_ai_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_airy_ai_f32
    function c_airy_aip(x, out, detail) bind(c, name='rm_special_airy_aip') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_airy_aip
    function c_airy_aip_f32(x, out, detail) bind(c, name='rm_special_airy_aip_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_airy_aip_f32
    function c_airy_bi(x, out, detail) bind(c, name='rm_special_airy_bi') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_airy_bi
    function c_airy_bi_f32(x, out, detail) bind(c, name='rm_special_airy_bi_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_airy_bi_f32
    function c_airy_bip(x, out, detail) bind(c, name='rm_special_airy_bip') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_airy_bip
    function c_airy_bip_f32(x, out, detail) bind(c, name='rm_special_airy_bip_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_airy_bip_f32
    function c_airy_aie(x, out, detail) bind(c, name='rm_special_airy_aie') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_airy_aie
    function c_airy_aie_f32(x, out, detail) bind(c, name='rm_special_airy_aie_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_airy_aie_f32
    function c_airy_aipe(x, out, detail) bind(c, name='rm_special_airy_aipe') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_airy_aipe
    function c_airy_aipe_f32(x, out, detail) bind(c, name='rm_special_airy_aipe_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_airy_aipe_f32
    function c_airy_bie(x, out, detail) bind(c, name='rm_special_airy_bie') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_airy_bie
    function c_airy_bie_f32(x, out, detail) bind(c, name='rm_special_airy_bie_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_airy_bie_f32
    function c_airy_bipe(x, out, detail) bind(c, name='rm_special_airy_bipe') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_airy_bipe
    function c_airy_bipe_f32(x, out, detail) bind(c, name='rm_special_airy_bipe_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_airy_bipe_f32
    function c_bessel_j0(x, out, detail) bind(c, name='rm_special_bessel_j0') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_j0
    function c_bessel_j0_f32(x, out, detail) bind(c, name='rm_special_bessel_j0_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_j0_f32
    function c_bessel_j1(x, out, detail) bind(c, name='rm_special_bessel_j1') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_j1
    function c_bessel_j1_f32(x, out, detail) bind(c, name='rm_special_bessel_j1_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_j1_f32
    function c_bessel_y0(x, out, detail) bind(c, name='rm_special_bessel_y0') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_y0
    function c_bessel_y0_f32(x, out, detail) bind(c, name='rm_special_bessel_y0_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_y0_f32
    function c_bessel_y1(x, out, detail) bind(c, name='rm_special_bessel_y1') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_y1
    function c_bessel_y1_f32(x, out, detail) bind(c, name='rm_special_bessel_y1_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_y1_f32
    function c_bessel_i0(x, out, detail) bind(c, name='rm_special_bessel_i0') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_i0
    function c_bessel_i0_f32(x, out, detail) bind(c, name='rm_special_bessel_i0_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_i0_f32
    function c_bessel_i1(x, out, detail) bind(c, name='rm_special_bessel_i1') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_i1
    function c_bessel_i1_f32(x, out, detail) bind(c, name='rm_special_bessel_i1_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_i1_f32
    function c_bessel_i0e(x, out, detail) bind(c, name='rm_special_bessel_i0e') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_i0e
    function c_bessel_i0e_f32(x, out, detail) bind(c, name='rm_special_bessel_i0e_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_i0e_f32
    function c_bessel_i1e(x, out, detail) bind(c, name='rm_special_bessel_i1e') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_i1e
    function c_bessel_i1e_f32(x, out, detail) bind(c, name='rm_special_bessel_i1e_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_i1e_f32
    function c_bessel_k0(x, out, detail) bind(c, name='rm_special_bessel_k0') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_k0
    function c_bessel_k0_f32(x, out, detail) bind(c, name='rm_special_bessel_k0_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_k0_f32
    function c_bessel_k1(x, out, detail) bind(c, name='rm_special_bessel_k1') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_k1
    function c_bessel_k1_f32(x, out, detail) bind(c, name='rm_special_bessel_k1_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_k1_f32
    function c_bessel_k0e(x, out, detail) bind(c, name='rm_special_bessel_k0e') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_k0e
    function c_bessel_k0e_f32(x, out, detail) bind(c, name='rm_special_bessel_k0e_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_k0e_f32
    function c_bessel_k1e(x, out, detail) bind(c, name='rm_special_bessel_k1e') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_k1e
    function c_bessel_k1e_f32(x, out, detail) bind(c, name='rm_special_bessel_k1e_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_k1e_f32
    function c_cosm1(x, out, detail) bind(c, name='rm_special_cosm1') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_cosm1
    function c_cosm1_f32(x, out, detail) bind(c, name='rm_special_cosm1_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_cosm1_f32
    function c_expit(x, out, detail) bind(c, name='rm_special_expit') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_expit
    function c_expit_f32(x, out, detail) bind(c, name='rm_special_expit_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_expit_f32
    function c_exprel(x, out, detail) bind(c, name='rm_special_exprel') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_exprel
    function c_exprel_f32(x, out, detail) bind(c, name='rm_special_exprel_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_exprel_f32
    function c_log1mexp(x, out, detail) bind(c, name='rm_special_log1mexp') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_log1mexp
    function c_log1mexp_f32(x, out, detail) bind(c, name='rm_special_log1mexp_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_log1mexp_f32
    function c_log1pexp(x, out, detail) bind(c, name='rm_special_log1pexp') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_log1pexp
    function c_log1pexp_f32(x, out, detail) bind(c, name='rm_special_log1pexp_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_log1pexp_f32
    function c_log1pmx(x, out, detail) bind(c, name='rm_special_log1pmx') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_log1pmx
    function c_log1pmx_f32(x, out, detail) bind(c, name='rm_special_log1pmx_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_log1pmx_f32
    function c_log_expit(x, out, detail) bind(c, name='rm_special_log_expit') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_log_expit
    function c_log_expit_f32(x, out, detail) bind(c, name='rm_special_log_expit_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_log_expit_f32
    function c_logit(p, out, detail) bind(c, name='rm_special_logit') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: p
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_logit
    function c_logit_f32(p, out, detail) bind(c, name='rm_special_logit_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: p
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_logit_f32
    function c_logaddexp(a, b, out, detail) bind(c, name='rm_special_logaddexp') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: a
      real(c_double), value :: b
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_logaddexp
    function c_logaddexp_f32(a, b, out, detail) bind(c, name='rm_special_logaddexp_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: a
      real(c_float), value :: b
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_logaddexp_f32
    function c_hypot3(x, y, z, out, detail) bind(c, name='rm_special_hypot3') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), value :: y
      real(c_double), value :: z
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_hypot3
    function c_hypot3_f32(x, y, z, out, detail) bind(c, name='rm_special_hypot3_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), value :: y
      real(c_float), value :: z
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_hypot3_f32
    function c_airy(x, out, detail) bind(c, name='rm_special_airy') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out(*)
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_airy
    function c_airy_f32(x, out, detail) bind(c, name='rm_special_airy_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out(*)
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_airy_f32
    function c_airy_scaled(x, out, detail) bind(c, name='rm_special_airy_scaled') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out(*)
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_airy_scaled
    function c_airy_scaled_f32(x, out, detail) bind(c, name='rm_special_airy_scaled_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out(*)
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_airy_scaled_f32
    function c_bessel_j_fill(x, out, len, detail) bind(c, name='rm_special_bessel_j_fill') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out(*)
      integer(c_int64_t), value :: len
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_j_fill
    function c_bessel_j_fill_f32(x, out, len, detail) bind(c, name='rm_special_bessel_j_fill_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out(*)
      integer(c_int64_t), value :: len
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_j_fill_f32
    function c_bessel_y_fill(x, out, len, detail) bind(c, name='rm_special_bessel_y_fill') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out(*)
      integer(c_int64_t), value :: len
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_y_fill
    function c_bessel_y_fill_f32(x, out, len, detail) bind(c, name='rm_special_bessel_y_fill_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out(*)
      integer(c_int64_t), value :: len
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_y_fill_f32
    function c_bessel_i_fill(x, out, len, detail) bind(c, name='rm_special_bessel_i_fill') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out(*)
      integer(c_int64_t), value :: len
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_i_fill
    function c_bessel_i_fill_f32(x, out, len, detail) bind(c, name='rm_special_bessel_i_fill_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out(*)
      integer(c_int64_t), value :: len
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_i_fill_f32
    function c_bessel_ie_fill(x, out, len, detail) bind(c, name='rm_special_bessel_ie_fill') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out(*)
      integer(c_int64_t), value :: len
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_ie_fill
    function c_bessel_ie_fill_f32(x, out, len, detail) bind(c, name='rm_special_bessel_ie_fill_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out(*)
      integer(c_int64_t), value :: len
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_ie_fill_f32
    function c_bessel_k_fill(x, out, len, detail) bind(c, name='rm_special_bessel_k_fill') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out(*)
      integer(c_int64_t), value :: len
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_k_fill
    function c_bessel_k_fill_f32(x, out, len, detail) bind(c, name='rm_special_bessel_k_fill_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out(*)
      integer(c_int64_t), value :: len
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_k_fill_f32
    function c_bessel_ke_fill(x, out, len, detail) bind(c, name='rm_special_bessel_ke_fill') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out(*)
      integer(c_int64_t), value :: len
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_ke_fill
    function c_bessel_ke_fill_f32(x, out, len, detail) bind(c, name='rm_special_bessel_ke_fill_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out(*)
      integer(c_int64_t), value :: len
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_ke_fill_f32
    function c_airy_ai_zeros(out, len, detail) bind(c, name='rm_special_airy_ai_zeros') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), intent(out) :: out(*)
      integer(c_int64_t), value :: len
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_airy_ai_zeros
    function c_airy_ai_zeros_f32(out, len, detail) bind(c, name='rm_special_airy_ai_zeros_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), intent(out) :: out(*)
      integer(c_int64_t), value :: len
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_airy_ai_zeros_f32
    function c_airy_aip_zeros(out, len, detail) bind(c, name='rm_special_airy_aip_zeros') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), intent(out) :: out(*)
      integer(c_int64_t), value :: len
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_airy_aip_zeros
    function c_airy_aip_zeros_f32(out, len, detail) bind(c, name='rm_special_airy_aip_zeros_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), intent(out) :: out(*)
      integer(c_int64_t), value :: len
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_airy_aip_zeros_f32
    function c_airy_bi_zeros(out, len, detail) bind(c, name='rm_special_airy_bi_zeros') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), intent(out) :: out(*)
      integer(c_int64_t), value :: len
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_airy_bi_zeros
    function c_airy_bi_zeros_f32(out, len, detail) bind(c, name='rm_special_airy_bi_zeros_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), intent(out) :: out(*)
      integer(c_int64_t), value :: len
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_airy_bi_zeros_f32
    function c_airy_bip_zeros(out, len, detail) bind(c, name='rm_special_airy_bip_zeros') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), intent(out) :: out(*)
      integer(c_int64_t), value :: len
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_airy_bip_zeros
    function c_airy_bip_zeros_f32(out, len, detail) bind(c, name='rm_special_airy_bip_zeros_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), intent(out) :: out(*)
      integer(c_int64_t), value :: len
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_airy_bip_zeros_f32
    function c_sinc(x, out, detail) bind(c, name='rm_special_sinc') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_sinc
    function c_sinc_f32(x, out, detail) bind(c, name='rm_special_sinc_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_sinc_f32
    function c_sinc_pi(x, out, detail) bind(c, name='rm_special_sinc_pi') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_sinc_pi
    function c_sinc_pi_f32(x, out, detail) bind(c, name='rm_special_sinc_pi_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_sinc_pi_f32
    function c_sqrt1pm1(x, out, detail) bind(c, name='rm_special_sqrt1pm1') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_sqrt1pm1
    function c_sqrt1pm1_f32(x, out, detail) bind(c, name='rm_special_sqrt1pm1_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_sqrt1pm1_f32
    function c_entr(x, out, detail) bind(c, name='rm_special_entr') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_entr
    function c_entr_f32(x, out, detail) bind(c, name='rm_special_entr_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_entr_f32
    function c_logsubexp(a, b, out, detail) bind(c, name='rm_special_logsubexp') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: a
      real(c_double), value :: b
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_logsubexp
    function c_logsubexp_f32(a, b, out, detail) bind(c, name='rm_special_logsubexp_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: a
      real(c_float), value :: b
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_logsubexp_f32
    function c_xlogy(x, y, out, detail) bind(c, name='rm_special_xlogy') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), value :: y
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_xlogy
    function c_xlogy_f32(x, y, out, detail) bind(c, name='rm_special_xlogy_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), value :: y
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_xlogy_f32
    function c_xlog1py(x, y, out, detail) bind(c, name='rm_special_xlog1py') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), value :: y
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_xlog1py
    function c_xlog1py_f32(x, y, out, detail) bind(c, name='rm_special_xlog1py_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), value :: y
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_xlog1py_f32
    function c_rel_entr(x, y, out, detail) bind(c, name='rm_special_rel_entr') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), value :: y
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_rel_entr
    function c_rel_entr_f32(x, y, out, detail) bind(c, name='rm_special_rel_entr_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), value :: y
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_rel_entr_f32
    function c_powm1(x, y, out, detail) bind(c, name='rm_special_powm1') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), value :: y
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_powm1
    function c_powm1_f32(x, y, out, detail) bind(c, name='rm_special_powm1_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), value :: y
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_powm1_f32
    function c_spherical_bessel_j(n, x, out, detail) bind(c, name='rm_special_spherical_bessel_j') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      integer(c_int32_t), value :: n
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_spherical_bessel_j
    function c_spherical_bessel_j_f32(n, x, out, detail) bind(c, name='rm_special_spherical_bessel_j_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      integer(c_int32_t), value :: n
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_spherical_bessel_j_f32
    function c_spherical_bessel_y(n, x, out, detail) bind(c, name='rm_special_spherical_bessel_y') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      integer(c_int32_t), value :: n
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_spherical_bessel_y
    function c_spherical_bessel_y_f32(n, x, out, detail) bind(c, name='rm_special_spherical_bessel_y_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      integer(c_int32_t), value :: n
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_spherical_bessel_y_f32
    function c_logsumexp(x, len, out, detail) bind(c, name='rm_special_logsumexp') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), intent(in) :: x(*)
      integer(c_int64_t), value :: len
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_logsumexp
    function c_logsumexp_f32(x, len, out, detail) bind(c, name='rm_special_logsumexp_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), intent(in) :: x(*)
      integer(c_int64_t), value :: len
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_logsumexp_f32
    function c_logsumexp_weighted(x, w, len, out, sign, detail) bind(c, name='rm_special_logsumexp_weighted') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_double), intent(in) :: x(*)
      real(c_double), intent(in) :: w(*)
      integer(c_int64_t), value :: len
      real(c_double), intent(out) :: out
      real(c_double), intent(out) :: sign
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_logsumexp_weighted
    function c_logsumexp_weighted_f32(x, w, len, out, sign, detail) bind(c, name='rm_special_logsumexp_weighted_f32') result(code)
      import :: c_int32_t, c_int64_t, c_double, c_float, rm_error_detail
      real(c_float), intent(in) :: x(*)
      real(c_float), intent(in) :: w(*)
      integer(c_int64_t), value :: len
      real(c_float), intent(out) :: out
      real(c_float), intent(out) :: sign
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_logsumexp_weighted_f32
    function c_bessel_in(n, x, out, detail) &
        bind(c, name='rm_special_bessel_in') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      integer(c_int32_t), value :: n
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_in
    function c_bessel_in_f32(n, x, out, detail) &
        bind(c, name='rm_special_bessel_in_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      integer(c_int32_t), value :: n
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_in_f32
    function c_bessel_ine(n, x, out, detail) &
        bind(c, name='rm_special_bessel_ine') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      integer(c_int32_t), value :: n
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_ine
    function c_bessel_ine_f32(n, x, out, detail) &
        bind(c, name='rm_special_bessel_ine_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      integer(c_int32_t), value :: n
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_ine_f32
    function c_bessel_jn(n, x, out, detail) &
        bind(c, name='rm_special_bessel_jn') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      integer(c_int32_t), value :: n
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_jn
    function c_bessel_jn_f32(n, x, out, detail) &
        bind(c, name='rm_special_bessel_jn_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      integer(c_int32_t), value :: n
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_jn_f32
    function c_bessel_kn(n, x, out, detail) &
        bind(c, name='rm_special_bessel_kn') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      integer(c_int32_t), value :: n
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_kn
    function c_bessel_kn_f32(n, x, out, detail) &
        bind(c, name='rm_special_bessel_kn_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      integer(c_int32_t), value :: n
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_kn_f32
    function c_bessel_kne(n, x, out, detail) &
        bind(c, name='rm_special_bessel_kne') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      integer(c_int32_t), value :: n
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_kne
    function c_bessel_kne_f32(n, x, out, detail) &
        bind(c, name='rm_special_bessel_kne_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      integer(c_int32_t), value :: n
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_kne_f32
    function c_bessel_yn(n, x, out, detail) &
        bind(c, name='rm_special_bessel_yn') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      integer(c_int32_t), value :: n
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_yn
    function c_bessel_yn_f32(n, x, out, detail) &
        bind(c, name='rm_special_bessel_yn_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      integer(c_int32_t), value :: n
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bessel_yn_f32
    function c_cos_integral(x, out, detail) &
        bind(c, name='rm_special_cos_integral') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_cos_integral
    function c_cos_integral_f32(x, out, detail) &
        bind(c, name='rm_special_cos_integral_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_cos_integral_f32
    function c_cos_integral_cin(x, out, detail) &
        bind(c, name='rm_special_cos_integral_cin') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_cos_integral_cin
    function c_cos_integral_cin_f32(x, out, detail) &
        bind(c, name='rm_special_cos_integral_cin_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_cos_integral_cin_f32
    function c_cosh_integral(x, out, detail) &
        bind(c, name='rm_special_cosh_integral') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_cosh_integral
    function c_cosh_integral_f32(x, out, detail) &
        bind(c, name='rm_special_cosh_integral_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_cosh_integral_f32
    function c_expint_ei(x, out, detail) &
        bind(c, name='rm_special_expint_ei') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_expint_ei
    function c_expint_ei_f32(x, out, detail) &
        bind(c, name='rm_special_expint_ei_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_expint_ei_f32
    function c_expint_ei_scaled(x, out, detail) &
        bind(c, name='rm_special_expint_ei_scaled') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_expint_ei_scaled
    function c_expint_ei_scaled_f32(x, out, detail) &
        bind(c, name='rm_special_expint_ei_scaled_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_expint_ei_scaled_f32
    function c_expint_ein(x, out, detail) &
        bind(c, name='rm_special_expint_ein') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_expint_ein
    function c_expint_ein_f32(x, out, detail) &
        bind(c, name='rm_special_expint_ein_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_expint_ein_f32
    function c_fermi_dirac(s, x, out, detail) &
        bind(c, name='rm_special_fermi_dirac') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: s
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_fermi_dirac
    function c_fermi_dirac_f32(s, x, out, detail) &
        bind(c, name='rm_special_fermi_dirac_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: s
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_fermi_dirac_f32
    function c_bose_einstein(s, x, out, detail) &
        bind(c, name='rm_special_bose_einstein') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: s
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bose_einstein
    function c_bose_einstein_f32(s, x, out, detail) &
        bind(c, name='rm_special_bose_einstein_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: s
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_bose_einstein_f32
    function c_erf_complex(re, im, out, detail) &
        bind(c, name='rm_special_erf_complex') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: re
      real(c_double), value :: im
      real(c_double), intent(out) :: out(2)
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_erf_complex
    function c_erf_complex_f32(re, im, out, detail) &
        bind(c, name='rm_special_erf_complex_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: re
      real(c_float), value :: im
      real(c_float), intent(out) :: out(2)
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_erf_complex_f32
    function c_erfc_complex(re, im, out, detail) &
        bind(c, name='rm_special_erfc_complex') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: re
      real(c_double), value :: im
      real(c_double), intent(out) :: out(2)
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_erfc_complex
    function c_erfc_complex_f32(re, im, out, detail) &
        bind(c, name='rm_special_erfc_complex_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: re
      real(c_float), value :: im
      real(c_float), intent(out) :: out(2)
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_erfc_complex_f32
    function c_erfi_complex(re, im, out, detail) &
        bind(c, name='rm_special_erfi_complex') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: re
      real(c_double), value :: im
      real(c_double), intent(out) :: out(2)
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_erfi_complex
    function c_erfi_complex_f32(re, im, out, detail) &
        bind(c, name='rm_special_erfi_complex_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: re
      real(c_float), value :: im
      real(c_float), intent(out) :: out(2)
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_erfi_complex_f32
    function c_faddeeva_w(re, im, out, detail) &
        bind(c, name='rm_special_faddeeva_w') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: re
      real(c_double), value :: im
      real(c_double), intent(out) :: out(2)
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_faddeeva_w
    function c_faddeeva_w_f32(re, im, out, detail) &
        bind(c, name='rm_special_faddeeva_w_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: re
      real(c_float), value :: im
      real(c_float), intent(out) :: out(2)
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_faddeeva_w_f32
    function c_dirichlet_l(re, im, q, n, out, detail) &
        bind(c, name='rm_special_dirichlet_l') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: re
      real(c_double), value :: im
      integer(c_int32_t), value :: q
      integer(c_int32_t), value :: n
      real(c_double), intent(out) :: out(2)
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_dirichlet_l
    function c_dirichlet_l_f32(re, im, q, n, out, detail) &
        bind(c, name='rm_special_dirichlet_l_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: re
      real(c_float), value :: im
      integer(c_int32_t), value :: q
      integer(c_int32_t), value :: n
      real(c_float), intent(out) :: out(2)
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_dirichlet_l_f32
    function c_dirichlet_character_value(q, n, m, out, detail) &
        bind(c, name='rm_special_dirichlet_character_value') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      integer(c_int32_t), value :: q
      integer(c_int32_t), value :: n
      integer(c_int32_t), value :: m
      real(c_double), intent(out) :: out(2)
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_dirichlet_character_value
    function c_dirichlet_character_value_f32(q, n, m, out, detail) &
        bind(c, name='rm_special_dirichlet_character_value_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      integer(c_int32_t), value :: q
      integer(c_int32_t), value :: n
      integer(c_int32_t), value :: m
      real(c_float), intent(out) :: out(2)
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_dirichlet_character_value_f32
    function c_dirichlet_character_info(q, n, out, detail) &
        bind(c, name='rm_special_dirichlet_character_info') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      integer(c_int32_t), value :: q
      integer(c_int32_t), value :: n
      integer(c_int32_t), intent(out) :: out(4)
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_dirichlet_character_info
    function c_fermi_dirac_minus_half(x, out, detail) &
        bind(c, name='rm_special_fermi_dirac_minus_half') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_fermi_dirac_minus_half
    function c_fermi_dirac_minus_half_f32(x, out, detail) &
        bind(c, name='rm_special_fermi_dirac_minus_half_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_fermi_dirac_minus_half_f32
    function c_fermi_dirac_half(x, out, detail) &
        bind(c, name='rm_special_fermi_dirac_half') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_fermi_dirac_half
    function c_fermi_dirac_half_f32(x, out, detail) &
        bind(c, name='rm_special_fermi_dirac_half_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_fermi_dirac_half_f32
    function c_fermi_dirac_three_halves(x, out, detail) &
        bind(c, name='rm_special_fermi_dirac_three_halves') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_fermi_dirac_three_halves
    function c_fermi_dirac_three_halves_f32(x, out, detail) &
        bind(c, name='rm_special_fermi_dirac_three_halves_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_fermi_dirac_three_halves_f32
    function c_fresnel_c(x, out, detail) &
        bind(c, name='rm_special_fresnel_c') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_fresnel_c
    function c_fresnel_c_f32(x, out, detail) &
        bind(c, name='rm_special_fresnel_c_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_fresnel_c_f32
    function c_fresnel_s(x, out, detail) &
        bind(c, name='rm_special_fresnel_s') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_fresnel_s
    function c_fresnel_s_f32(x, out, detail) &
        bind(c, name='rm_special_fresnel_s_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_fresnel_s_f32
    function c_fresnel_f(x, out, detail) &
        bind(c, name='rm_special_fresnel_f') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_fresnel_f
    function c_fresnel_f_f32(x, out, detail) &
        bind(c, name='rm_special_fresnel_f_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_fresnel_f_f32
    function c_fresnel_g(x, out, detail) &
        bind(c, name='rm_special_fresnel_g') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_fresnel_g
    function c_fresnel_g_f32(x, out, detail) &
        bind(c, name='rm_special_fresnel_g_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_fresnel_g_f32
    function c_hardy_z(x, out, detail) &
        bind(c, name='rm_special_hardy_z') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_hardy_z
    function c_hardy_z_f32(x, out, detail) &
        bind(c, name='rm_special_hardy_z_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_hardy_z_f32
    function c_lambert_w0(x, out, detail) &
        bind(c, name='rm_special_lambert_w0') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_lambert_w0
    function c_lambert_w0_f32(x, out, detail) &
        bind(c, name='rm_special_lambert_w0_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_lambert_w0_f32
    function c_lambert_wm1(x, out, detail) &
        bind(c, name='rm_special_lambert_wm1') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_lambert_wm1
    function c_lambert_wm1_f32(x, out, detail) &
        bind(c, name='rm_special_lambert_wm1_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_lambert_wm1_f32
    function c_lambert_w0_prime(x, out, detail) &
        bind(c, name='rm_special_lambert_w0_prime') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_lambert_w0_prime
    function c_lambert_w0_prime_f32(x, out, detail) &
        bind(c, name='rm_special_lambert_w0_prime_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_lambert_w0_prime_f32
    function c_lambert_wm1_prime(x, out, detail) &
        bind(c, name='rm_special_lambert_wm1_prime') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_lambert_wm1_prime
    function c_lambert_wm1_prime_f32(x, out, detail) &
        bind(c, name='rm_special_lambert_wm1_prime_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_lambert_wm1_prime_f32
    function c_lambert_w0_branch(p, out, detail) &
        bind(c, name='rm_special_lambert_w0_branch') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: p
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_lambert_w0_branch
    function c_lambert_w0_branch_f32(p, out, detail) &
        bind(c, name='rm_special_lambert_w0_branch_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: p
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_lambert_w0_branch_f32
    function c_lambert_wm1_branch(p, out, detail) &
        bind(c, name='rm_special_lambert_wm1_branch') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: p
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_lambert_wm1_branch
    function c_lambert_wm1_branch_f32(p, out, detail) &
        bind(c, name='rm_special_lambert_wm1_branch_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: p
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_lambert_wm1_branch_f32
    function c_lambert_w0_prime_branch(p, out, detail) &
        bind(c, name='rm_special_lambert_w0_prime_branch') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: p
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_lambert_w0_prime_branch
    function c_lambert_w0_prime_branch_f32(p, out, detail) &
        bind(c, name='rm_special_lambert_w0_prime_branch_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: p
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_lambert_w0_prime_branch_f32
    function c_lambert_wm1_prime_branch(p, out, detail) &
        bind(c, name='rm_special_lambert_wm1_prime_branch') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: p
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_lambert_wm1_prime_branch
    function c_lambert_wm1_prime_branch_f32(p, out, detail) &
        bind(c, name='rm_special_lambert_wm1_prime_branch_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: p
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_lambert_wm1_prime_branch_f32
    function c_hyp1f1(a, b, x, out, detail) &
        bind(c, name='rm_special_hyp1f1') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: a
      real(c_double), value :: b
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_hyp1f1
    function c_hyp1f1_f32(a, b, x, out, detail) &
        bind(c, name='rm_special_hyp1f1_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: a
      real(c_float), value :: b
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_hyp1f1_f32
    function c_hyp1f1_regularized(a, b, x, out, detail) &
        bind(c, name='rm_special_hyp1f1_regularized') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: a
      real(c_double), value :: b
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_hyp1f1_regularized
    function c_hyp1f1_regularized_f32(a, b, x, out, detail) &
        bind(c, name='rm_special_hyp1f1_regularized_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: a
      real(c_float), value :: b
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_hyp1f1_regularized_f32
    function c_hyperu(a, b, x, out, detail) &
        bind(c, name='rm_special_hyperu') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: a
      real(c_double), value :: b
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_hyperu
    function c_hyperu_f32(a, b, x, out, detail) &
        bind(c, name='rm_special_hyperu_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: a
      real(c_float), value :: b
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_hyperu_f32
    function c_hyp2f1(a, b, c, x, out, detail) &
        bind(c, name='rm_special_hyp2f1') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: a
      real(c_double), value :: b
      real(c_double), value :: c
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_hyp2f1
    function c_hyp2f1_f32(a, b, c, x, out, detail) &
        bind(c, name='rm_special_hyp2f1_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: a
      real(c_float), value :: b
      real(c_float), value :: c
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_hyp2f1_f32
    function c_hyp2f1_regularized(a, b, c, x, out, detail) &
        bind(c, name='rm_special_hyp2f1_regularized') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: a
      real(c_double), value :: b
      real(c_double), value :: c
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_hyp2f1_regularized
    function c_hyp2f1_regularized_f32(a, b, c, x, out, detail) &
        bind(c, name='rm_special_hyp2f1_regularized_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: a
      real(c_float), value :: b
      real(c_float), value :: c
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_hyp2f1_regularized_f32
    function c_fresnel(x, out_a, out_b, detail) &
        bind(c, name='rm_special_fresnel') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out_a, out_b
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_fresnel
    function c_fresnel_f32(x, out_a, out_b, detail) &
        bind(c, name='rm_special_fresnel_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out_a, out_b
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_fresnel_f32
    function c_hurwitz_zeta_complex(re, im, a, out, detail) &
        bind(c, name='rm_special_hurwitz_zeta_complex') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: re
      real(c_double), value :: im
      real(c_double), value :: a
      real(c_double), intent(out) :: out(2)
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_hurwitz_zeta_complex
    function c_hurwitz_zeta_complex_f32(re, im, a, out, detail) &
        bind(c, name='rm_special_hurwitz_zeta_complex_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: re
      real(c_float), value :: im
      real(c_float), value :: a
      real(c_float), intent(out) :: out(2)
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_hurwitz_zeta_complex_f32
    function c_gram_point(n, out, detail) &
        bind(c, name='rm_special_gram_point') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      integer(c_int32_t), value :: n
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_gram_point
    function c_gram_point_f32(n, out, detail) &
        bind(c, name='rm_special_gram_point_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      integer(c_int32_t), value :: n
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_gram_point_f32

    function c_function_count() bind(c, name='rm_special_function_count') result(count)
      import :: c_int32_t
      integer(c_int32_t) :: count
    end function c_function_count
    function c_function_name(id, buffer, capacity) bind(c, name='rm_special_function_name') result(code)
      import :: c_int32_t, c_char, c_size_t
      integer(c_int32_t), value :: id
      character(kind=c_char) :: buffer(*)
      integer(c_size_t), value :: capacity
      integer(c_int32_t) :: code
    end function c_function_name
    function c_sin_cos_integral(x, out_a, out_b, detail) &
        bind(c, name='rm_special_sin_cos_integral') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out_a, out_b
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_sin_cos_integral
    function c_sin_cos_integral_f32(x, out_a, out_b, detail) &
        bind(c, name='rm_special_sin_cos_integral_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out_a, out_b
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_sin_cos_integral_f32
    function c_ln_hyp1f1(a, b, x, out, detail) &
        bind(c, name='rm_special_ln_hyp1f1') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: a
      real(c_double), value :: b
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_ln_hyp1f1
    function c_ln_hyp1f1_f32(a, b, x, out, detail) &
        bind(c, name='rm_special_ln_hyp1f1_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: a
      real(c_float), value :: b
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_ln_hyp1f1_f32
    function c_riemann_siegel_theta(t, out, detail) &
        bind(c, name='rm_special_riemann_siegel_theta') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: t
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_riemann_siegel_theta
    function c_riemann_siegel_theta_f32(t, out, detail) &
        bind(c, name='rm_special_riemann_siegel_theta_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: t
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_riemann_siegel_theta_f32
    function c_polylog(s, x, out, detail) &
        bind(c, name='rm_special_polylog') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: s
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_polylog
    function c_polylog_f32(s, x, out, detail) &
        bind(c, name='rm_special_polylog_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: s
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_polylog_f32
    function c_zeta_complex(re, im, out, detail) &
        bind(c, name='rm_special_zeta_complex') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: re
      real(c_double), value :: im
      real(c_double), intent(out) :: out(2)
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_zeta_complex
    function c_zeta_complex_f32(re, im, out, detail) &
        bind(c, name='rm_special_zeta_complex_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: re
      real(c_float), value :: im
      real(c_float), intent(out) :: out(2)
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_zeta_complex_f32
    function c_zeta_zero(n, out, detail) &
        bind(c, name='rm_special_zeta_zero') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      integer(c_int32_t), value :: n
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_zeta_zero
    function c_zeta_zero_f32(n, out, detail) &
        bind(c, name='rm_special_zeta_zero_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      integer(c_int32_t), value :: n
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_zeta_zero_f32
    function c_stieltjes_gamma(k, out, detail) &
        bind(c, name='rm_special_stieltjes_gamma') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      integer(c_int32_t), value :: k
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_stieltjes_gamma
    function c_stieltjes_gamma_f32(k, out, detail) &
        bind(c, name='rm_special_stieltjes_gamma_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      integer(c_int32_t), value :: k
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_stieltjes_gamma_f32
    function c_log_integral(x, out, detail) &
        bind(c, name='rm_special_log_integral') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_log_integral
    function c_log_integral_f32(x, out, detail) &
        bind(c, name='rm_special_log_integral_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_log_integral_f32
    function c_log_integral_offset(x, out, detail) &
        bind(c, name='rm_special_log_integral_offset') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_log_integral_offset
    function c_log_integral_offset_f32(x, out, detail) &
        bind(c, name='rm_special_log_integral_offset_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_log_integral_offset_f32
    function c_sin_integral(x, out, detail) &
        bind(c, name='rm_special_sin_integral') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_sin_integral
    function c_sin_integral_f32(x, out, detail) &
        bind(c, name='rm_special_sin_integral_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_sin_integral_f32
    function c_sin_integral_si(x, out, detail) &
        bind(c, name='rm_special_sin_integral_si') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_sin_integral_si
    function c_sin_integral_si_f32(x, out, detail) &
        bind(c, name='rm_special_sin_integral_si_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_sin_integral_si_f32
    function c_sinh_integral(x, out, detail) &
        bind(c, name='rm_special_sinh_integral') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_sinh_integral
    function c_sinh_integral_f32(x, out, detail) &
        bind(c, name='rm_special_sinh_integral_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_sinh_integral_f32
    function c_trig_integral_f(x, out, detail) &
        bind(c, name='rm_special_trig_integral_f') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_trig_integral_f
    function c_trig_integral_f_f32(x, out, detail) &
        bind(c, name='rm_special_trig_integral_f_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_trig_integral_f_f32
    function c_trig_integral_g(x, out, detail) &
        bind(c, name='rm_special_trig_integral_g') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_trig_integral_g
    function c_trig_integral_g_f32(x, out, detail) &
        bind(c, name='rm_special_trig_integral_g_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_trig_integral_g_f32
    function c_wright_omega(x, out, detail) &
        bind(c, name='rm_special_wright_omega') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_wright_omega
    function c_wright_omega_f32(x, out, detail) &
        bind(c, name='rm_special_wright_omega_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_wright_omega_f32
    function c_wright_omega_prime(x, out, detail) &
        bind(c, name='rm_special_wright_omega_prime') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_wright_omega_prime
    function c_wright_omega_prime_f32(x, out, detail) &
        bind(c, name='rm_special_wright_omega_prime_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_wright_omega_prime_f32
    function c_voigt_profile(x, sigma, gamma, out, detail) &
        bind(c, name='rm_special_voigt_profile') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), value :: sigma
      real(c_double), value :: gamma
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_voigt_profile
    function c_voigt_profile_f32(x, sigma, gamma, out, detail) &
        bind(c, name='rm_special_voigt_profile_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), value :: sigma
      real(c_float), value :: gamma
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_voigt_profile_f32
    function c_voigt_profile_dx(x, sigma, gamma, out, detail) &
        bind(c, name='rm_special_voigt_profile_dx') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), value :: sigma
      real(c_double), value :: gamma
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_voigt_profile_dx
    function c_voigt_profile_dx_f32(x, sigma, gamma, out, detail) &
        bind(c, name='rm_special_voigt_profile_dx_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), value :: sigma
      real(c_float), value :: gamma
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_voigt_profile_dx_f32
    function c_voigt_profile_dsigma(x, sigma, gamma, out, detail) &
        bind(c, name='rm_special_voigt_profile_dsigma') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), value :: sigma
      real(c_double), value :: gamma
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_voigt_profile_dsigma
    function c_voigt_profile_dsigma_f32(x, sigma, gamma, out, detail) &
        bind(c, name='rm_special_voigt_profile_dsigma_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), value :: sigma
      real(c_float), value :: gamma
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_voigt_profile_dsigma_f32
    function c_voigt_profile_dgamma(x, sigma, gamma, out, detail) &
        bind(c, name='rm_special_voigt_profile_dgamma') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_double), value :: x
      real(c_double), value :: sigma
      real(c_double), value :: gamma
      real(c_double), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_voigt_profile_dgamma
    function c_voigt_profile_dgamma_f32(x, sigma, gamma, out, detail) &
        bind(c, name='rm_special_voigt_profile_dgamma_f32') result(code)
      import :: c_int32_t, c_double, c_float, rm_error_detail
      real(c_float), value :: x
      real(c_float), value :: sigma
      real(c_float), value :: gamma
      real(c_float), intent(out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_voigt_profile_dgamma_f32
  end interface

  ! airy, bessel and stable helpers
  interface rm_airy_ai
    module procedure rm_airy_ai_f64, rm_airy_ai_f32
  end interface rm_airy_ai
  public :: rm_airy_ai, rm_airy_ai_f64, rm_airy_ai_f32
  interface rm_airy_aip
    module procedure rm_airy_aip_f64, rm_airy_aip_f32
  end interface rm_airy_aip
  public :: rm_airy_aip, rm_airy_aip_f64, rm_airy_aip_f32
  interface rm_airy_bi
    module procedure rm_airy_bi_f64, rm_airy_bi_f32
  end interface rm_airy_bi
  public :: rm_airy_bi, rm_airy_bi_f64, rm_airy_bi_f32
  interface rm_airy_bip
    module procedure rm_airy_bip_f64, rm_airy_bip_f32
  end interface rm_airy_bip
  public :: rm_airy_bip, rm_airy_bip_f64, rm_airy_bip_f32
  interface rm_airy_aie
    module procedure rm_airy_aie_f64, rm_airy_aie_f32
  end interface rm_airy_aie
  public :: rm_airy_aie, rm_airy_aie_f64, rm_airy_aie_f32
  interface rm_airy_aipe
    module procedure rm_airy_aipe_f64, rm_airy_aipe_f32
  end interface rm_airy_aipe
  public :: rm_airy_aipe, rm_airy_aipe_f64, rm_airy_aipe_f32
  interface rm_airy_bie
    module procedure rm_airy_bie_f64, rm_airy_bie_f32
  end interface rm_airy_bie
  public :: rm_airy_bie, rm_airy_bie_f64, rm_airy_bie_f32
  interface rm_airy_bipe
    module procedure rm_airy_bipe_f64, rm_airy_bipe_f32
  end interface rm_airy_bipe
  public :: rm_airy_bipe, rm_airy_bipe_f64, rm_airy_bipe_f32
  interface rm_bessel_j0
    module procedure rm_bessel_j0_f64, rm_bessel_j0_f32
  end interface rm_bessel_j0
  public :: rm_bessel_j0, rm_bessel_j0_f64, rm_bessel_j0_f32
  interface rm_bessel_j1
    module procedure rm_bessel_j1_f64, rm_bessel_j1_f32
  end interface rm_bessel_j1
  public :: rm_bessel_j1, rm_bessel_j1_f64, rm_bessel_j1_f32
  interface rm_bessel_y0
    module procedure rm_bessel_y0_f64, rm_bessel_y0_f32
  end interface rm_bessel_y0
  public :: rm_bessel_y0, rm_bessel_y0_f64, rm_bessel_y0_f32
  interface rm_bessel_y1
    module procedure rm_bessel_y1_f64, rm_bessel_y1_f32
  end interface rm_bessel_y1
  public :: rm_bessel_y1, rm_bessel_y1_f64, rm_bessel_y1_f32
  interface rm_bessel_i0
    module procedure rm_bessel_i0_f64, rm_bessel_i0_f32
  end interface rm_bessel_i0
  public :: rm_bessel_i0, rm_bessel_i0_f64, rm_bessel_i0_f32
  interface rm_bessel_i1
    module procedure rm_bessel_i1_f64, rm_bessel_i1_f32
  end interface rm_bessel_i1
  public :: rm_bessel_i1, rm_bessel_i1_f64, rm_bessel_i1_f32
  interface rm_bessel_i0e
    module procedure rm_bessel_i0e_f64, rm_bessel_i0e_f32
  end interface rm_bessel_i0e
  public :: rm_bessel_i0e, rm_bessel_i0e_f64, rm_bessel_i0e_f32
  interface rm_bessel_i1e
    module procedure rm_bessel_i1e_f64, rm_bessel_i1e_f32
  end interface rm_bessel_i1e
  public :: rm_bessel_i1e, rm_bessel_i1e_f64, rm_bessel_i1e_f32
  interface rm_bessel_k0
    module procedure rm_bessel_k0_f64, rm_bessel_k0_f32
  end interface rm_bessel_k0
  public :: rm_bessel_k0, rm_bessel_k0_f64, rm_bessel_k0_f32
  interface rm_bessel_k1
    module procedure rm_bessel_k1_f64, rm_bessel_k1_f32
  end interface rm_bessel_k1
  public :: rm_bessel_k1, rm_bessel_k1_f64, rm_bessel_k1_f32
  interface rm_bessel_k0e
    module procedure rm_bessel_k0e_f64, rm_bessel_k0e_f32
  end interface rm_bessel_k0e
  public :: rm_bessel_k0e, rm_bessel_k0e_f64, rm_bessel_k0e_f32
  interface rm_bessel_k1e
    module procedure rm_bessel_k1e_f64, rm_bessel_k1e_f32
  end interface rm_bessel_k1e
  public :: rm_bessel_k1e, rm_bessel_k1e_f64, rm_bessel_k1e_f32
  interface rm_cosm1
    module procedure rm_cosm1_f64, rm_cosm1_f32
  end interface rm_cosm1
  public :: rm_cosm1, rm_cosm1_f64, rm_cosm1_f32
  interface rm_expit
    module procedure rm_expit_f64, rm_expit_f32
  end interface rm_expit
  public :: rm_expit, rm_expit_f64, rm_expit_f32
  interface rm_exprel
    module procedure rm_exprel_f64, rm_exprel_f32
  end interface rm_exprel
  public :: rm_exprel, rm_exprel_f64, rm_exprel_f32
  interface rm_log1mexp
    module procedure rm_log1mexp_f64, rm_log1mexp_f32
  end interface rm_log1mexp
  public :: rm_log1mexp, rm_log1mexp_f64, rm_log1mexp_f32
  interface rm_log1pexp
    module procedure rm_log1pexp_f64, rm_log1pexp_f32
  end interface rm_log1pexp
  public :: rm_log1pexp, rm_log1pexp_f64, rm_log1pexp_f32
  interface rm_log1pmx
    module procedure rm_log1pmx_f64, rm_log1pmx_f32
  end interface rm_log1pmx
  public :: rm_log1pmx, rm_log1pmx_f64, rm_log1pmx_f32
  interface rm_log_expit
    module procedure rm_log_expit_f64, rm_log_expit_f32
  end interface rm_log_expit
  public :: rm_log_expit, rm_log_expit_f64, rm_log_expit_f32
  interface rm_logit
    module procedure rm_logit_f64, rm_logit_f32
  end interface rm_logit
  public :: rm_logit, rm_logit_f64, rm_logit_f32
  interface rm_logaddexp
    module procedure rm_logaddexp_f64, rm_logaddexp_f32
  end interface rm_logaddexp
  public :: rm_logaddexp, rm_logaddexp_f64, rm_logaddexp_f32
  interface rm_hypot3
    module procedure rm_hypot3_f64, rm_hypot3_f32
  end interface rm_hypot3
  public :: rm_hypot3, rm_hypot3_f64, rm_hypot3_f32
  interface rm_airy
    module procedure rm_airy_f64, rm_airy_f32
  end interface rm_airy
  public :: rm_airy, rm_airy_f64, rm_airy_f32
  interface rm_airy_scaled
    module procedure rm_airy_scaled_f64, rm_airy_scaled_f32
  end interface rm_airy_scaled
  public :: rm_airy_scaled, rm_airy_scaled_f64, rm_airy_scaled_f32
  interface rm_bessel_j_fill
    module procedure rm_bessel_j_fill_f64, rm_bessel_j_fill_f32
  end interface rm_bessel_j_fill
  public :: rm_bessel_j_fill, rm_bessel_j_fill_f64, rm_bessel_j_fill_f32
  interface rm_bessel_y_fill
    module procedure rm_bessel_y_fill_f64, rm_bessel_y_fill_f32
  end interface rm_bessel_y_fill
  public :: rm_bessel_y_fill, rm_bessel_y_fill_f64, rm_bessel_y_fill_f32
  interface rm_bessel_i_fill
    module procedure rm_bessel_i_fill_f64, rm_bessel_i_fill_f32
  end interface rm_bessel_i_fill
  public :: rm_bessel_i_fill, rm_bessel_i_fill_f64, rm_bessel_i_fill_f32
  interface rm_bessel_ie_fill
    module procedure rm_bessel_ie_fill_f64, rm_bessel_ie_fill_f32
  end interface rm_bessel_ie_fill
  public :: rm_bessel_ie_fill, rm_bessel_ie_fill_f64, rm_bessel_ie_fill_f32
  interface rm_bessel_k_fill
    module procedure rm_bessel_k_fill_f64, rm_bessel_k_fill_f32
  end interface rm_bessel_k_fill
  public :: rm_bessel_k_fill, rm_bessel_k_fill_f64, rm_bessel_k_fill_f32
  interface rm_bessel_ke_fill
    module procedure rm_bessel_ke_fill_f64, rm_bessel_ke_fill_f32
  end interface rm_bessel_ke_fill
  public :: rm_bessel_ke_fill, rm_bessel_ke_fill_f64, rm_bessel_ke_fill_f32
  interface rm_airy_ai_zeros
    module procedure rm_airy_ai_zeros_f64, rm_airy_ai_zeros_f32
  end interface rm_airy_ai_zeros
  public :: rm_airy_ai_zeros, rm_airy_ai_zeros_f64, rm_airy_ai_zeros_f32
  interface rm_airy_aip_zeros
    module procedure rm_airy_aip_zeros_f64, rm_airy_aip_zeros_f32
  end interface rm_airy_aip_zeros
  public :: rm_airy_aip_zeros, rm_airy_aip_zeros_f64, rm_airy_aip_zeros_f32
  interface rm_airy_bi_zeros
    module procedure rm_airy_bi_zeros_f64, rm_airy_bi_zeros_f32
  end interface rm_airy_bi_zeros
  public :: rm_airy_bi_zeros, rm_airy_bi_zeros_f64, rm_airy_bi_zeros_f32
  interface rm_airy_bip_zeros
    module procedure rm_airy_bip_zeros_f64, rm_airy_bip_zeros_f32
  end interface rm_airy_bip_zeros
  public :: rm_airy_bip_zeros, rm_airy_bip_zeros_f64, rm_airy_bip_zeros_f32
  ! stable helpers, part 2
  interface rm_sinc
    module procedure rm_sinc_f64, rm_sinc_f32
  end interface rm_sinc
  public :: rm_sinc, rm_sinc_f64, rm_sinc_f32
  interface rm_sinc_pi
    module procedure rm_sinc_pi_f64, rm_sinc_pi_f32
  end interface rm_sinc_pi
  public :: rm_sinc_pi, rm_sinc_pi_f64, rm_sinc_pi_f32
  interface rm_sqrt1pm1
    module procedure rm_sqrt1pm1_f64, rm_sqrt1pm1_f32
  end interface rm_sqrt1pm1
  public :: rm_sqrt1pm1, rm_sqrt1pm1_f64, rm_sqrt1pm1_f32
  interface rm_entr
    module procedure rm_entr_f64, rm_entr_f32
  end interface rm_entr
  public :: rm_entr, rm_entr_f64, rm_entr_f32
  interface rm_logsubexp
    module procedure rm_logsubexp_f64, rm_logsubexp_f32
  end interface rm_logsubexp
  public :: rm_logsubexp, rm_logsubexp_f64, rm_logsubexp_f32
  interface rm_xlogy
    module procedure rm_xlogy_f64, rm_xlogy_f32
  end interface rm_xlogy
  public :: rm_xlogy, rm_xlogy_f64, rm_xlogy_f32
  interface rm_xlog1py
    module procedure rm_xlog1py_f64, rm_xlog1py_f32
  end interface rm_xlog1py
  public :: rm_xlog1py, rm_xlog1py_f64, rm_xlog1py_f32
  interface rm_rel_entr
    module procedure rm_rel_entr_f64, rm_rel_entr_f32
  end interface rm_rel_entr
  public :: rm_rel_entr, rm_rel_entr_f64, rm_rel_entr_f32
  interface rm_powm1
    module procedure rm_powm1_f64, rm_powm1_f32
  end interface rm_powm1
  public :: rm_powm1, rm_powm1_f64, rm_powm1_f32
  interface rm_spherical_bessel_j
    module procedure rm_spherical_bessel_j_f64, rm_spherical_bessel_j_f32
  end interface rm_spherical_bessel_j
  public :: rm_spherical_bessel_j, rm_spherical_bessel_j_f64, rm_spherical_bessel_j_f32
  interface rm_spherical_bessel_y
    module procedure rm_spherical_bessel_y_f64, rm_spherical_bessel_y_f32
  end interface rm_spherical_bessel_y
  public :: rm_spherical_bessel_y, rm_spherical_bessel_y_f64, rm_spherical_bessel_y_f32
  interface rm_logsumexp
    module procedure rm_logsumexp_f64, rm_logsumexp_f32
  end interface rm_logsumexp
  public :: rm_logsumexp, rm_logsumexp_f64, rm_logsumexp_f32
  interface rm_logsumexp_weighted
    module procedure rm_logsumexp_weighted_f64, rm_logsumexp_weighted_f32
  end interface rm_logsumexp_weighted
  public :: rm_logsumexp_weighted, rm_logsumexp_weighted_f64, rm_logsumexp_weighted_f32

  interface
    function c_function_id(name, id) bind(c, name='rm_special_function_id') result(code)
      import :: c_char, c_int32_t
      character(kind=c_char), dimension(*), intent(in) :: name
      integer(c_int32_t), intent(out) :: id
      integer(c_int32_t) :: code
    end function c_function_id
    function c_function_arity(id) bind(c, name='rm_special_function_arity') result(n)
      import :: c_int32_t
      integer(c_int32_t), value :: id
      integer(c_int32_t) :: n
    end function c_function_arity
    function c_call_batch(id, rows, n_inputs, inputs, n_outputs, outputs, row_status) &
        bind(c, name='rm_special_call_batch') result(code)
      import :: c_int32_t, c_size_t, c_ptr
      integer(c_int32_t), value :: id
      integer(c_size_t), value :: rows, n_inputs, n_outputs
      type(c_ptr), intent(in) :: inputs(*), outputs(*)
      integer(c_int32_t), intent(out) :: row_status(*)
      integer(c_int32_t) :: code
    end function c_call_batch
    function c_call_batch_stats(id, rows, first_row, n_inputs, inputs, output, row_status, stats) &
        bind(c, name='rm_special_call_batch_stats') result(code)
      import :: c_int32_t, c_int64_t, c_size_t, c_ptr, c_bulk_stats
      integer(c_int32_t), value :: id
      integer(c_size_t), value :: rows, n_inputs
      integer(c_int64_t), value :: first_row
      type(c_ptr), intent(in) :: inputs(*)
      type(c_ptr), value :: output
      integer(c_int32_t), intent(out) :: row_status(*)
      type(c_bulk_stats), intent(inout) :: stats
      integer(c_int32_t) :: code
    end function c_call_batch_stats
    function c_summary_init(summaries, n) bind(c, name='rm_special_summary_init') result(code)
      import :: c_int32_t, c_size_t, c_ptr
      type(c_ptr), value :: summaries
      integer(c_size_t), value :: n
      integer(c_int32_t) :: code
    end function c_summary_init
    function c_summary_values_get(summary, values) bind(c, name='rm_special_summary_values_get') result(code)
      import :: c_int32_t, rm_summary, rm_summary_values
      type(rm_summary), intent(in) :: summary
      type(rm_summary_values), intent(out) :: values
      integer(c_int32_t) :: code
    end function c_summary_values_get
    function c_summary_merge(into, other) &
        bind(c, name='rm_special_summary_merge') result(code)
      import :: c_int32_t, rm_summary
      type(rm_summary), intent(inout) :: into
      type(rm_summary), intent(in) :: other
      integer(c_int32_t) :: code
    end function c_summary_merge
    function c_bulk_stats_merge(into, other) bind(c, name='rm_special_bulk_stats_merge') result(code)
      import :: c_int32_t, c_bulk_stats
      type(c_bulk_stats), intent(inout) :: into
      type(c_bulk_stats), intent(in) :: other
      integer(c_int32_t) :: code
    end function c_bulk_stats_merge
  end interface

  interface rm_bessel_in
    module procedure rm_bessel_in_f64, rm_bessel_in_f32
  end interface rm_bessel_in
  public :: rm_bessel_in, rm_bessel_in_f64, rm_bessel_in_f32
  interface rm_bessel_ine
    module procedure rm_bessel_ine_f64, rm_bessel_ine_f32
  end interface rm_bessel_ine
  public :: rm_bessel_ine, rm_bessel_ine_f64, rm_bessel_ine_f32
  interface rm_bessel_jn
    module procedure rm_bessel_jn_f64, rm_bessel_jn_f32
  end interface rm_bessel_jn
  public :: rm_bessel_jn, rm_bessel_jn_f64, rm_bessel_jn_f32
  interface rm_bessel_kn
    module procedure rm_bessel_kn_f64, rm_bessel_kn_f32
  end interface rm_bessel_kn
  public :: rm_bessel_kn, rm_bessel_kn_f64, rm_bessel_kn_f32
  interface rm_bessel_kne
    module procedure rm_bessel_kne_f64, rm_bessel_kne_f32
  end interface rm_bessel_kne
  public :: rm_bessel_kne, rm_bessel_kne_f64, rm_bessel_kne_f32
  interface rm_bessel_yn
    module procedure rm_bessel_yn_f64, rm_bessel_yn_f32
  end interface rm_bessel_yn
  public :: rm_bessel_yn, rm_bessel_yn_f64, rm_bessel_yn_f32
  interface rm_cos_integral
    module procedure rm_cos_integral_f64, rm_cos_integral_f32
  end interface rm_cos_integral
  public :: rm_cos_integral, rm_cos_integral_f64, rm_cos_integral_f32
  interface rm_cos_integral_cin
    module procedure rm_cos_integral_cin_f64, rm_cos_integral_cin_f32
  end interface rm_cos_integral_cin
  public :: rm_cos_integral_cin, rm_cos_integral_cin_f64, rm_cos_integral_cin_f32
  interface rm_cosh_integral
    module procedure rm_cosh_integral_f64, rm_cosh_integral_f32
  end interface rm_cosh_integral
  public :: rm_cosh_integral, rm_cosh_integral_f64, rm_cosh_integral_f32
  interface rm_expint_ei
    module procedure rm_expint_ei_f64, rm_expint_ei_f32
  end interface rm_expint_ei
  public :: rm_expint_ei, rm_expint_ei_f64, rm_expint_ei_f32
  interface rm_expint_ei_scaled
    module procedure rm_expint_ei_scaled_f64, rm_expint_ei_scaled_f32
  end interface rm_expint_ei_scaled
  public :: rm_expint_ei_scaled, rm_expint_ei_scaled_f64, rm_expint_ei_scaled_f32
  interface rm_expint_ein
    module procedure rm_expint_ein_f64, rm_expint_ein_f32
  end interface rm_expint_ein
  public :: rm_expint_ein, rm_expint_ein_f64, rm_expint_ein_f32
  interface rm_fermi_dirac
    module procedure rm_fermi_dirac_f64, rm_fermi_dirac_f32
  end interface rm_fermi_dirac
  public :: rm_fermi_dirac, rm_fermi_dirac_f64, rm_fermi_dirac_f32
  interface rm_bose_einstein
    module procedure rm_bose_einstein_f64, rm_bose_einstein_f32
  end interface rm_bose_einstein
  public :: rm_bose_einstein, rm_bose_einstein_f64, rm_bose_einstein_f32
  interface rm_erf_complex
    module procedure rm_erf_complex_f64, rm_erf_complex_f32
  end interface rm_erf_complex
  public :: rm_erf_complex, rm_erf_complex_f64, rm_erf_complex_f32
  interface rm_erfc_complex
    module procedure rm_erfc_complex_f64, rm_erfc_complex_f32
  end interface rm_erfc_complex
  public :: rm_erfc_complex, rm_erfc_complex_f64, rm_erfc_complex_f32
  interface rm_erfi_complex
    module procedure rm_erfi_complex_f64, rm_erfi_complex_f32
  end interface rm_erfi_complex
  public :: rm_erfi_complex, rm_erfi_complex_f64, rm_erfi_complex_f32
  interface rm_faddeeva_w
    module procedure rm_faddeeva_w_f64, rm_faddeeva_w_f32
  end interface rm_faddeeva_w
  public :: rm_faddeeva_w, rm_faddeeva_w_f64, rm_faddeeva_w_f32
  interface rm_dirichlet_l
    module procedure rm_dirichlet_l_f64, rm_dirichlet_l_f32
  end interface rm_dirichlet_l
  public :: rm_dirichlet_l, rm_dirichlet_l_f64, rm_dirichlet_l_f32
  interface rm_dirichlet_character_value
    module procedure rm_dirichlet_character_value_f64, rm_dirichlet_character_value_f32
  end interface rm_dirichlet_character_value
  public :: rm_dirichlet_character_value, rm_dirichlet_character_value_f64, rm_dirichlet_character_value_f32
  interface rm_dirichlet_character_info
    module procedure rm_dirichlet_character_info_f64
  end interface rm_dirichlet_character_info
  public :: rm_dirichlet_character_info, rm_dirichlet_character_info_f64
  interface rm_fermi_dirac_minus_half
    module procedure rm_fermi_dirac_minus_half_f64, rm_fermi_dirac_minus_half_f32
  end interface rm_fermi_dirac_minus_half
  public :: rm_fermi_dirac_minus_half, rm_fermi_dirac_minus_half_f64, rm_fermi_dirac_minus_half_f32
  interface rm_fermi_dirac_half
    module procedure rm_fermi_dirac_half_f64, rm_fermi_dirac_half_f32
  end interface rm_fermi_dirac_half
  public :: rm_fermi_dirac_half, rm_fermi_dirac_half_f64, rm_fermi_dirac_half_f32
  interface rm_fermi_dirac_three_halves
    module procedure rm_fermi_dirac_three_halves_f64, rm_fermi_dirac_three_halves_f32
  end interface rm_fermi_dirac_three_halves
  public :: rm_fermi_dirac_three_halves, rm_fermi_dirac_three_halves_f64, rm_fermi_dirac_three_halves_f32
  interface rm_fresnel_c
    module procedure rm_fresnel_c_f64, rm_fresnel_c_f32
  end interface rm_fresnel_c
  public :: rm_fresnel_c, rm_fresnel_c_f64, rm_fresnel_c_f32
  interface rm_fresnel_s
    module procedure rm_fresnel_s_f64, rm_fresnel_s_f32
  end interface rm_fresnel_s
  public :: rm_fresnel_s, rm_fresnel_s_f64, rm_fresnel_s_f32
  interface rm_fresnel_f
    module procedure rm_fresnel_f_f64, rm_fresnel_f_f32
  end interface rm_fresnel_f
  public :: rm_fresnel_f, rm_fresnel_f_f64, rm_fresnel_f_f32
  interface rm_fresnel_g
    module procedure rm_fresnel_g_f64, rm_fresnel_g_f32
  end interface rm_fresnel_g
  public :: rm_fresnel_g, rm_fresnel_g_f64, rm_fresnel_g_f32
  interface rm_hardy_z
    module procedure rm_hardy_z_f64, rm_hardy_z_f32
  end interface rm_hardy_z
  public :: rm_hardy_z, rm_hardy_z_f64, rm_hardy_z_f32
  interface rm_lambert_w0
    module procedure rm_lambert_w0_f64, rm_lambert_w0_f32
  end interface rm_lambert_w0
  public :: rm_lambert_w0, rm_lambert_w0_f64, rm_lambert_w0_f32
  interface rm_lambert_wm1
    module procedure rm_lambert_wm1_f64, rm_lambert_wm1_f32
  end interface rm_lambert_wm1
  public :: rm_lambert_wm1, rm_lambert_wm1_f64, rm_lambert_wm1_f32
  interface rm_lambert_w0_prime
    module procedure rm_lambert_w0_prime_f64, rm_lambert_w0_prime_f32
  end interface rm_lambert_w0_prime
  public :: rm_lambert_w0_prime, rm_lambert_w0_prime_f64, rm_lambert_w0_prime_f32
  interface rm_lambert_wm1_prime
    module procedure rm_lambert_wm1_prime_f64, rm_lambert_wm1_prime_f32
  end interface rm_lambert_wm1_prime
  public :: rm_lambert_wm1_prime, rm_lambert_wm1_prime_f64, rm_lambert_wm1_prime_f32
  interface rm_lambert_w0_branch
    module procedure rm_lambert_w0_branch_f64, rm_lambert_w0_branch_f32
  end interface rm_lambert_w0_branch
  public :: rm_lambert_w0_branch, rm_lambert_w0_branch_f64, rm_lambert_w0_branch_f32
  interface rm_lambert_wm1_branch
    module procedure rm_lambert_wm1_branch_f64, rm_lambert_wm1_branch_f32
  end interface rm_lambert_wm1_branch
  public :: rm_lambert_wm1_branch, rm_lambert_wm1_branch_f64, rm_lambert_wm1_branch_f32
  interface rm_lambert_w0_prime_branch
    module procedure rm_lambert_w0_prime_branch_f64, rm_lambert_w0_prime_branch_f32
  end interface rm_lambert_w0_prime_branch
  public :: rm_lambert_w0_prime_branch, rm_lambert_w0_prime_branch_f64, rm_lambert_w0_prime_branch_f32
  interface rm_lambert_wm1_prime_branch
    module procedure rm_lambert_wm1_prime_branch_f64, rm_lambert_wm1_prime_branch_f32
  end interface rm_lambert_wm1_prime_branch
  public :: rm_lambert_wm1_prime_branch, rm_lambert_wm1_prime_branch_f64, rm_lambert_wm1_prime_branch_f32
  interface rm_hyp1f1
    module procedure rm_hyp1f1_f64, rm_hyp1f1_f32
  end interface rm_hyp1f1
  public :: rm_hyp1f1, rm_hyp1f1_f64, rm_hyp1f1_f32
  interface rm_hyp1f1_regularized
    module procedure rm_hyp1f1_regularized_f64, rm_hyp1f1_regularized_f32
  end interface rm_hyp1f1_regularized
  public :: rm_hyp1f1_regularized, rm_hyp1f1_regularized_f64, rm_hyp1f1_regularized_f32
  interface rm_hyperu
    module procedure rm_hyperu_f64, rm_hyperu_f32
  end interface rm_hyperu
  public :: rm_hyperu, rm_hyperu_f64, rm_hyperu_f32
  interface rm_hyp2f1
    module procedure rm_hyp2f1_f64, rm_hyp2f1_f32
  end interface rm_hyp2f1
  public :: rm_hyp2f1, rm_hyp2f1_f64, rm_hyp2f1_f32
  interface rm_hyp2f1_regularized
    module procedure rm_hyp2f1_regularized_f64, rm_hyp2f1_regularized_f32
  end interface rm_hyp2f1_regularized
  public :: rm_hyp2f1_regularized, rm_hyp2f1_regularized_f64, rm_hyp2f1_regularized_f32
  interface rm_fresnel
    module procedure rm_fresnel_f64, rm_fresnel_f32
  end interface rm_fresnel
  public :: rm_fresnel, rm_fresnel_f64, rm_fresnel_f32
  interface rm_hurwitz_zeta_complex
    module procedure rm_hurwitz_zeta_complex_f64, rm_hurwitz_zeta_complex_f32
  end interface rm_hurwitz_zeta_complex
  public :: rm_hurwitz_zeta_complex, rm_hurwitz_zeta_complex_f64, rm_hurwitz_zeta_complex_f32
  interface rm_gram_point
    module procedure rm_gram_point_f64, rm_gram_point_f32
  end interface rm_gram_point
  public :: rm_gram_point, rm_gram_point_f64, rm_gram_point_f32
  public :: rm_function_count, rm_function_name
  interface rm_hyp1f1; module procedure rm_hyp1f1_u; end interface rm_hyp1f1
  interface rm_hyperu; module procedure rm_hyperu_u; end interface rm_hyperu
  interface rm_lambert_w0; module procedure rm_lambert_w0_u; end interface rm_lambert_w0
  interface rm_lambert_wm1; module procedure rm_lambert_wm1_u; end interface rm_lambert_wm1
  interface rm_sin_cos_integral
    module procedure rm_sin_cos_integral_f64, rm_sin_cos_integral_f32
  end interface rm_sin_cos_integral
  public :: rm_sin_cos_integral, rm_sin_cos_integral_f64, rm_sin_cos_integral_f32
  interface rm_ln_hyp1f1
    module procedure rm_ln_hyp1f1_f64, rm_ln_hyp1f1_f32
  end interface rm_ln_hyp1f1
  public :: rm_ln_hyp1f1, rm_ln_hyp1f1_f64, rm_ln_hyp1f1_f32
  interface rm_riemann_siegel_theta
    module procedure rm_riemann_siegel_theta_f64, rm_riemann_siegel_theta_f32
  end interface rm_riemann_siegel_theta
  public :: rm_riemann_siegel_theta, rm_riemann_siegel_theta_f64, rm_riemann_siegel_theta_f32
  interface rm_polylog
    module procedure rm_polylog_f64, rm_polylog_f32
  end interface rm_polylog
  public :: rm_polylog, rm_polylog_f64, rm_polylog_f32
  interface rm_zeta_complex
    module procedure rm_zeta_complex_f64, rm_zeta_complex_f32
  end interface rm_zeta_complex
  public :: rm_zeta_complex, rm_zeta_complex_f64, rm_zeta_complex_f32
  interface rm_zeta_zero
    module procedure rm_zeta_zero_f64, rm_zeta_zero_f32
  end interface rm_zeta_zero
  public :: rm_zeta_zero, rm_zeta_zero_f64, rm_zeta_zero_f32
  interface rm_stieltjes_gamma
    module procedure rm_stieltjes_gamma_f64, rm_stieltjes_gamma_f32
  end interface rm_stieltjes_gamma
  public :: rm_stieltjes_gamma, rm_stieltjes_gamma_f64, rm_stieltjes_gamma_f32
  interface rm_log_integral
    module procedure rm_log_integral_f64, rm_log_integral_f32
  end interface rm_log_integral
  public :: rm_log_integral, rm_log_integral_f64, rm_log_integral_f32
  interface rm_log_integral_offset
    module procedure rm_log_integral_offset_f64, rm_log_integral_offset_f32
  end interface rm_log_integral_offset
  public :: rm_log_integral_offset, rm_log_integral_offset_f64, rm_log_integral_offset_f32
  interface rm_sin_integral
    module procedure rm_sin_integral_f64, rm_sin_integral_f32
  end interface rm_sin_integral
  public :: rm_sin_integral, rm_sin_integral_f64, rm_sin_integral_f32
  interface rm_sin_integral_si
    module procedure rm_sin_integral_si_f64, rm_sin_integral_si_f32
  end interface rm_sin_integral_si
  public :: rm_sin_integral_si, rm_sin_integral_si_f64, rm_sin_integral_si_f32
  interface rm_sinh_integral
    module procedure rm_sinh_integral_f64, rm_sinh_integral_f32
  end interface rm_sinh_integral
  public :: rm_sinh_integral, rm_sinh_integral_f64, rm_sinh_integral_f32
  interface rm_trig_integral_f
    module procedure rm_trig_integral_f_f64, rm_trig_integral_f_f32
  end interface rm_trig_integral_f
  public :: rm_trig_integral_f, rm_trig_integral_f_f64, rm_trig_integral_f_f32
  interface rm_trig_integral_g
    module procedure rm_trig_integral_g_f64, rm_trig_integral_g_f32
  end interface rm_trig_integral_g
  public :: rm_trig_integral_g, rm_trig_integral_g_f64, rm_trig_integral_g_f32
  interface rm_wright_omega
    module procedure rm_wright_omega_f64, rm_wright_omega_f32
  end interface rm_wright_omega
  public :: rm_wright_omega, rm_wright_omega_f64, rm_wright_omega_f32
  interface rm_wright_omega_prime
    module procedure rm_wright_omega_prime_f64, rm_wright_omega_prime_f32
  end interface rm_wright_omega_prime
  public :: rm_wright_omega_prime, rm_wright_omega_prime_f64, rm_wright_omega_prime_f32
  interface rm_voigt_profile
    module procedure rm_voigt_profile_f64, rm_voigt_profile_f32
  end interface rm_voigt_profile
  public :: rm_voigt_profile, rm_voigt_profile_f64, rm_voigt_profile_f32
  interface rm_voigt_profile_dx
    module procedure rm_voigt_profile_dx_f64, rm_voigt_profile_dx_f32
  end interface rm_voigt_profile_dx
  public :: rm_voigt_profile_dx, rm_voigt_profile_dx_f64, rm_voigt_profile_dx_f32
  interface rm_voigt_profile_dsigma
    module procedure rm_voigt_profile_dsigma_f64, rm_voigt_profile_dsigma_f32
  end interface rm_voigt_profile_dsigma
  public :: rm_voigt_profile_dsigma, rm_voigt_profile_dsigma_f64, rm_voigt_profile_dsigma_f32
  interface rm_voigt_profile_dgamma
    module procedure rm_voigt_profile_dgamma_f64, rm_voigt_profile_dgamma_f32
  end interface rm_voigt_profile_dgamma
  public :: rm_voigt_profile_dgamma, rm_voigt_profile_dgamma_f64, rm_voigt_profile_dgamma_f32
  public :: rm_summary_merge
  interface rm_wright_omega; module procedure rm_wright_omega_u; end interface rm_wright_omega
  interface rm_voigt_profile; module procedure rm_voigt_profile_u; end interface rm_voigt_profile
  interface rm_gamma
    module procedure rm_gamma_f64, rm_gamma_f32
  end interface rm_gamma
  public :: rm_gamma, rm_gamma_f64, rm_gamma_f32
  interface rm_ln_gamma
    module procedure rm_ln_gamma_f64, rm_ln_gamma_f32
  end interface rm_ln_gamma
  public :: rm_ln_gamma, rm_ln_gamma_f64, rm_ln_gamma_f32
  interface rm_gamma_sign
    module procedure rm_gamma_sign_f64, rm_gamma_sign_f32
  end interface rm_gamma_sign
  public :: rm_gamma_sign, rm_gamma_sign_f64, rm_gamma_sign_f32
  interface rm_digamma
    module procedure rm_digamma_f64, rm_digamma_f32
  end interface rm_digamma
  public :: rm_digamma, rm_digamma_f64, rm_digamma_f32
  interface rm_trigamma
    module procedure rm_trigamma_f64, rm_trigamma_f32
  end interface rm_trigamma
  public :: rm_trigamma, rm_trigamma_f64, rm_trigamma_f32
  interface rm_erf
    module procedure rm_erf_f64, rm_erf_f32
  end interface rm_erf
  public :: rm_erf, rm_erf_f64, rm_erf_f32
  interface rm_erfc
    module procedure rm_erfc_f64, rm_erfc_f32
  end interface rm_erfc
  public :: rm_erfc, rm_erfc_f64, rm_erfc_f32
  interface rm_erfcx
    module procedure rm_erfcx_f64, rm_erfcx_f32
  end interface rm_erfcx
  public :: rm_erfcx, rm_erfcx_f64, rm_erfcx_f32
  interface rm_dawson
    module procedure rm_dawson_f64, rm_dawson_f32
  end interface rm_dawson
  public :: rm_dawson, rm_dawson_f64, rm_dawson_f32
  interface rm_erf_inv
    module procedure rm_erf_inv_f64, rm_erf_inv_f32
  end interface rm_erf_inv
  public :: rm_erf_inv, rm_erf_inv_f64, rm_erf_inv_f32
  interface rm_erfc_inv
    module procedure rm_erfc_inv_f64, rm_erfc_inv_f32
  end interface rm_erfc_inv
  public :: rm_erfc_inv, rm_erfc_inv_f64, rm_erfc_inv_f32
  interface rm_beta
    module procedure rm_beta_f64, rm_beta_f32
  end interface rm_beta
  public :: rm_beta, rm_beta_f64, rm_beta_f32
  interface rm_ln_beta
    module procedure rm_ln_beta_f64, rm_ln_beta_f32
  end interface rm_ln_beta
  public :: rm_ln_beta, rm_ln_beta_f64, rm_ln_beta_f32
  interface rm_gamma_ratio
    module procedure rm_gamma_ratio_f64, rm_gamma_ratio_f32
  end interface rm_gamma_ratio
  public :: rm_gamma_ratio, rm_gamma_ratio_f64, rm_gamma_ratio_f32
  interface rm_pochhammer
    module procedure rm_pochhammer_f64, rm_pochhammer_f32
  end interface rm_pochhammer
  public :: rm_pochhammer, rm_pochhammer_f64, rm_pochhammer_f32
  interface rm_gamma_p
    module procedure rm_gamma_p_f64, rm_gamma_p_f32
  end interface rm_gamma_p
  public :: rm_gamma_p, rm_gamma_p_f64, rm_gamma_p_f32
  interface rm_gamma_q
    module procedure rm_gamma_q_f64, rm_gamma_q_f32
  end interface rm_gamma_q
  public :: rm_gamma_q, rm_gamma_q_f64, rm_gamma_q_f32
  interface rm_gamma_p_inv
    module procedure rm_gamma_p_inv_f64, rm_gamma_p_inv_f32
  end interface rm_gamma_p_inv
  public :: rm_gamma_p_inv, rm_gamma_p_inv_f64, rm_gamma_p_inv_f32
  interface rm_gamma_q_inv
    module procedure rm_gamma_q_inv_f64, rm_gamma_q_inv_f32
  end interface rm_gamma_q_inv
  public :: rm_gamma_q_inv, rm_gamma_q_inv_f64, rm_gamma_q_inv_f32
  interface rm_beta_inc
    module procedure rm_beta_inc_f64, rm_beta_inc_f32
  end interface rm_beta_inc
  public :: rm_beta_inc, rm_beta_inc_f64, rm_beta_inc_f32
  interface rm_beta_inc_inv
    module procedure rm_beta_inc_inv_f64, rm_beta_inc_inv_f32
  end interface rm_beta_inc_inv
  public :: rm_beta_inc_inv, rm_beta_inc_inv_f64, rm_beta_inc_inv_f32
  interface rm_erfi
    module procedure rm_erfi_f64, rm_erfi_f32
  end interface rm_erfi
  public :: rm_erfi, rm_erfi_f64, rm_erfi_f32
  interface rm_ln_erfc
    module procedure rm_ln_erfc_f64, rm_ln_erfc_f32
  end interface rm_ln_erfc
  public :: rm_ln_erfc, rm_ln_erfc_f64, rm_ln_erfc_f32
  interface rm_normal_cdf
    module procedure rm_normal_cdf_f64, rm_normal_cdf_f32
  end interface rm_normal_cdf
  public :: rm_normal_cdf, rm_normal_cdf_f64, rm_normal_cdf_f32
  interface rm_ln_normal_cdf
    module procedure rm_ln_normal_cdf_f64, rm_ln_normal_cdf_f32
  end interface rm_ln_normal_cdf
  public :: rm_ln_normal_cdf, rm_ln_normal_cdf_f64, rm_ln_normal_cdf_f32
  interface rm_normal_quantile
    module procedure rm_normal_quantile_f64, rm_normal_quantile_f32
  end interface rm_normal_quantile
  public :: rm_normal_quantile, rm_normal_quantile_f64, rm_normal_quantile_f32
  interface rm_normal_quantile_upper
    module procedure rm_normal_quantile_upper_f64, rm_normal_quantile_upper_f32
  end interface rm_normal_quantile_upper
  public :: rm_normal_quantile_upper, rm_normal_quantile_upper_f64, rm_normal_quantile_upper_f32
  interface rm_ln_normal_quantile
    module procedure rm_ln_normal_quantile_f64, rm_ln_normal_quantile_f32
  end interface rm_ln_normal_quantile
  public :: rm_ln_normal_quantile, rm_ln_normal_quantile_f64, rm_ln_normal_quantile_f32
  interface rm_binomial
    module procedure rm_binomial_f64, rm_binomial_f32
  end interface rm_binomial
  public :: rm_binomial, rm_binomial_f64, rm_binomial_f32
  interface rm_ln_binomial
    module procedure rm_ln_binomial_f64, rm_ln_binomial_f32
  end interface rm_ln_binomial
  public :: rm_ln_binomial, rm_ln_binomial_f64, rm_ln_binomial_f32
  interface rm_ln_pochhammer
    module procedure rm_ln_pochhammer_f64, rm_ln_pochhammer_f32
  end interface rm_ln_pochhammer
  public :: rm_ln_pochhammer, rm_ln_pochhammer_f64, rm_ln_pochhammer_f32
  interface rm_beta_inc_c
    module procedure rm_beta_inc_c_f64, rm_beta_inc_c_f32
  end interface rm_beta_inc_c
  public :: rm_beta_inc_c, rm_beta_inc_c_f64, rm_beta_inc_c_f32
  interface rm_student_t_cdf
    module procedure rm_student_t_cdf_f64, rm_student_t_cdf_f32
  end interface rm_student_t_cdf
  public :: rm_student_t_cdf, rm_student_t_cdf_f64, rm_student_t_cdf_f32
  interface rm_f_cdf
    module procedure rm_f_cdf_f64, rm_f_cdf_f32
  end interface rm_f_cdf
  public :: rm_f_cdf, rm_f_cdf_f64, rm_f_cdf_f32
  interface rm_f_sf
    module procedure rm_f_sf_f64, rm_f_sf_f32
  end interface rm_f_sf
  public :: rm_f_sf, rm_f_sf_f64, rm_f_sf_f32
  interface rm_binomial_cdf
    module procedure rm_binomial_cdf_f64, rm_binomial_cdf_f32
  end interface rm_binomial_cdf
  public :: rm_binomial_cdf, rm_binomial_cdf_f64, rm_binomial_cdf_f32
  interface rm_chi2_cdf
    module procedure rm_chi2_cdf_f64, rm_chi2_cdf_f32
  end interface rm_chi2_cdf
  public :: rm_chi2_cdf, rm_chi2_cdf_f64, rm_chi2_cdf_f32
  interface rm_chi2_sf
    module procedure rm_chi2_sf_f64, rm_chi2_sf_f32
  end interface rm_chi2_sf
  public :: rm_chi2_sf, rm_chi2_sf_f64, rm_chi2_sf_f32
  interface rm_chi_square_quantile
    module procedure rm_chi_square_quantile_f64, rm_chi_square_quantile_f32
  end interface rm_chi_square_quantile
  public :: rm_chi_square_quantile, rm_chi_square_quantile_f64, rm_chi_square_quantile_f32
  interface rm_chi_square_quantile_upper
    module procedure rm_chi_square_quantile_upper_f64, rm_chi_square_quantile_upper_f32
  end interface rm_chi_square_quantile_upper
  public :: rm_chi_square_quantile_upper, rm_chi_square_quantile_upper_f64, rm_chi_square_quantile_upper_f32
  interface rm_poisson_cdf
    module procedure rm_poisson_cdf_f64, rm_poisson_cdf_f32
  end interface rm_poisson_cdf
  public :: rm_poisson_cdf, rm_poisson_cdf_f64, rm_poisson_cdf_f32
  interface rm_poisson_sf
    module procedure rm_poisson_sf_f64, rm_poisson_sf_f32
  end interface rm_poisson_sf
  public :: rm_poisson_sf, rm_poisson_sf_f64, rm_poisson_sf_f32
  interface rm_student_t_sf
    module procedure rm_student_t_sf_f64, rm_student_t_sf_f32
  end interface rm_student_t_sf
  public :: rm_student_t_sf, rm_student_t_sf_f64, rm_student_t_sf_f32
  interface rm_student_t_ppf
    module procedure rm_student_t_ppf_f64, rm_student_t_ppf_f32
  end interface rm_student_t_ppf
  public :: rm_student_t_ppf, rm_student_t_ppf_f64, rm_student_t_ppf_f32
  interface rm_student_t_two_sided_quantile
    module procedure rm_student_t_two_sided_quantile_f64, rm_student_t_two_sided_quantile_f32
  end interface rm_student_t_two_sided_quantile
  public :: rm_student_t_two_sided_quantile, rm_student_t_two_sided_quantile_f64, rm_student_t_two_sided_quantile_f32
  interface rm_gamma_dist_cdf
    module procedure rm_gamma_dist_cdf_f64, rm_gamma_dist_cdf_f32
  end interface rm_gamma_dist_cdf
  public :: rm_gamma_dist_cdf, rm_gamma_dist_cdf_f64, rm_gamma_dist_cdf_f32
  interface rm_gamma_dist_sf
    module procedure rm_gamma_dist_sf_f64, rm_gamma_dist_sf_f32
  end interface rm_gamma_dist_sf
  public :: rm_gamma_dist_sf, rm_gamma_dist_sf_f64, rm_gamma_dist_sf_f32
  interface rm_gamma_dist_quantile
    module procedure rm_gamma_dist_quantile_f64, rm_gamma_dist_quantile_f32
  end interface rm_gamma_dist_quantile
  public :: rm_gamma_dist_quantile, rm_gamma_dist_quantile_f64, rm_gamma_dist_quantile_f32
  interface rm_f_quantile
    module procedure rm_f_quantile_f64, rm_f_quantile_f32
  end interface rm_f_quantile
  public :: rm_f_quantile, rm_f_quantile_f64, rm_f_quantile_f32
  interface rm_f_quantile_upper
    module procedure rm_f_quantile_upper_f64, rm_f_quantile_upper_f32
  end interface rm_f_quantile_upper
  public :: rm_f_quantile_upper, rm_f_quantile_upper_f64, rm_f_quantile_upper_f32
  interface rm_binomial_sf
    module procedure rm_binomial_sf_f64, rm_binomial_sf_f32
  end interface rm_binomial_sf
  public :: rm_binomial_sf, rm_binomial_sf_f64, rm_binomial_sf_f32
  interface rm_neg_binomial_cdf
    module procedure rm_neg_binomial_cdf_f64, rm_neg_binomial_cdf_f32
  end interface rm_neg_binomial_cdf
  public :: rm_neg_binomial_cdf, rm_neg_binomial_cdf_f64, rm_neg_binomial_cdf_f32
  interface rm_expint_en
    module procedure rm_expint_en_f64, rm_expint_en_f32
  end interface rm_expint_en
  public :: rm_expint_en, rm_expint_en_f64, rm_expint_en_f32
  interface rm_expint_e1
    module procedure rm_expint_e1_f64, rm_expint_e1_f32
  end interface rm_expint_e1
  public :: rm_expint_e1, rm_expint_e1_f64, rm_expint_e1_f32
  interface rm_polygamma
    module procedure rm_polygamma_f64, rm_polygamma_f32
  end interface rm_polygamma
  public :: rm_polygamma, rm_polygamma_f64, rm_polygamma_f32
  interface rm_hurwitz_zeta
    module procedure rm_hurwitz_zeta_f64, rm_hurwitz_zeta_f32
  end interface rm_hurwitz_zeta
  public :: rm_hurwitz_zeta, rm_hurwitz_zeta_f64, rm_hurwitz_zeta_f32
  interface rm_zeta
    module procedure rm_zeta_f64, rm_zeta_f32
  end interface rm_zeta
  public :: rm_zeta, rm_zeta_f64, rm_zeta_f32
  interface rm_zetac
    module procedure rm_zetac_f64, rm_zetac_f32
  end interface rm_zetac
  public :: rm_zetac, rm_zetac_f64, rm_zetac_f32
  interface rm_dilog
    module procedure rm_dilog_f64, rm_dilog_f32
  end interface rm_dilog
  public :: rm_dilog, rm_dilog_f64, rm_dilog_f32
  interface rm_dirichlet_eta
    module procedure rm_dirichlet_eta_f64, rm_dirichlet_eta_f32
  end interface rm_dirichlet_eta
  public :: rm_dirichlet_eta, rm_dirichlet_eta_f64, rm_dirichlet_eta_f32
  interface rm_struve_h0
    module procedure rm_struve_h0_f64, rm_struve_h0_f32
  end interface rm_struve_h0
  public :: rm_struve_h0, rm_struve_h0_f64, rm_struve_h0_f32
  interface rm_struve_h1
    module procedure rm_struve_h1_f64, rm_struve_h1_f32
  end interface rm_struve_h1
  public :: rm_struve_h1, rm_struve_h1_f64, rm_struve_h1_f32
  interface rm_struve_l0
    module procedure rm_struve_l0_f64, rm_struve_l0_f32
  end interface rm_struve_l0
  public :: rm_struve_l0, rm_struve_l0_f64, rm_struve_l0_f32
  interface rm_struve_l1
    module procedure rm_struve_l1_f64, rm_struve_l1_f32
  end interface rm_struve_l1
  public :: rm_struve_l1, rm_struve_l1_f64, rm_struve_l1_f32

  ! The C functions with the ending _propagate. All have this one shape.
  abstract interface
    function c_prop_t(i, c, o, g, d) bind(c) result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*)
      type(c_ptr), value :: c
      type(c_measured_out) :: o
      real(c_double) :: g(*)
      type(rm_error_detail) :: d
      integer(c_int32_t) :: code
    end function c_prop_t
  end interface

  abstract interface
    function c_prop_n_t(n, i, c, o, g, d) bind(c) result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      integer(c_int32_t), value :: n
      type(c_measured) :: i(*)
      type(c_ptr), value :: c
      type(c_measured_out) :: o
      real(c_double) :: g(*)
      type(rm_error_detail) :: d
      integer(c_int32_t) :: code
    end function c_prop_n_t
    function c_prop_kn_t(k, n, i, c, o, g, d) bind(c) result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      real(c_double), value :: k, n
      type(c_measured) :: i(*)
      type(c_ptr), value :: c
      type(c_measured_out) :: o
      real(c_double) :: g(*)
      type(rm_error_detail) :: d
      integer(c_int32_t) :: code
    end function c_prop_kn_t
  end interface

  interface
    function c_p_gamma(i, c, o, g, d) bind(c, name='rm_special_gamma_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_gamma
    function c_p_ln_gamma(i, c, o, g, d) bind(c, name='rm_special_ln_gamma_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_ln_gamma
    function c_p_digamma(i, c, o, g, d) bind(c, name='rm_special_digamma_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_digamma
    function c_p_trigamma(i, c, o, g, d) bind(c, name='rm_special_trigamma_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_trigamma
    function c_p_erf(i, c, o, g, d) bind(c, name='rm_special_erf_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_erf
    function c_p_erfc(i, c, o, g, d) bind(c, name='rm_special_erfc_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_erfc
    function c_p_erfcx(i, c, o, g, d) bind(c, name='rm_special_erfcx_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_erfcx
    function c_p_dawson(i, c, o, g, d) bind(c, name='rm_special_dawson_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_dawson
    function c_p_beta(i, c, o, g, d) bind(c, name='rm_special_beta_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_beta
    function c_p_ln_beta(i, c, o, g, d) bind(c, name='rm_special_ln_beta_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_ln_beta
    function c_p_gamma_ratio(i, c, o, g, d) bind(c, name='rm_special_gamma_ratio_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_gamma_ratio
    function c_p_pochhammer(i, c, o, g, d) bind(c, name='rm_special_pochhammer_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_pochhammer
    function c_p_gamma_p(i, c, o, g, d) bind(c, name='rm_special_gamma_p_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_gamma_p
    function c_p_gamma_q(i, c, o, g, d) bind(c, name='rm_special_gamma_q_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_gamma_q
    function c_p_gamma_p_inv(i, c, o, g, d) bind(c, name='rm_special_gamma_p_inv_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_gamma_p_inv
    function c_p_gamma_q_inv(i, c, o, g, d) bind(c, name='rm_special_gamma_q_inv_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_gamma_q_inv
    function c_p_beta_inc(i, c, o, g, d) bind(c, name='rm_special_beta_inc_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_beta_inc
    function c_p_beta_inc_inv(i, c, o, g, d) bind(c, name='rm_special_beta_inc_inv_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_beta_inc_inv
    function c_p_binomial(i, c, o, g, d) bind(c, name='rm_special_binomial_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_binomial
    function c_p_binomial_cdf(k, n, i, c, o, g, d) bind(c, name='rm_special_binomial_cdf_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      real(c_double), value :: k
      real(c_double), value :: n
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_binomial_cdf
    function c_p_log1pexp(i, c, o, g, d) bind(c, name='rm_special_log1pexp_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_log1pexp
    function c_p_logit(i, c, o, g, d) bind(c, name='rm_special_logit_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_logit
    function c_p_expit(i, c, o, g, d) bind(c, name='rm_special_expit_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_expit
    function c_p_sinc(i, c, o, g, d) bind(c, name='rm_special_sinc_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_sinc
    function c_p_exprel(i, c, o, g, d) bind(c, name='rm_special_exprel_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_exprel
    function c_p_xlogy(i, c, o, g, d) bind(c, name='rm_special_xlogy_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_xlogy
    function c_p_dilog(i, c, o, g, d) bind(c, name='rm_special_dilog_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_dilog
    function c_p_dirichlet_eta(i, c, o, g, d) bind(c, name='rm_special_dirichlet_eta_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_dirichlet_eta
    function c_p_erfc_inv(i, c, o, g, d) bind(c, name='rm_special_erfc_inv_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_erfc_inv
    function c_p_expint_en(n, i, c, o, g, d) bind(c, name='rm_special_expint_en_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      integer(c_int32_t), value :: n
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_expint_en
    function c_p_f_cdf(i, c, o, g, d) bind(c, name='rm_special_f_cdf_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_f_cdf
    function c_p_f_sf(i, c, o, g, d) bind(c, name='rm_special_f_sf_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_f_sf
    function c_p_hurwitz_zeta(i, c, o, g, d) bind(c, name='rm_special_hurwitz_zeta_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_hurwitz_zeta
    function c_p_ln_binomial(i, c, o, g, d) bind(c, name='rm_special_ln_binomial_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_ln_binomial
    function c_p_ln_erfc(i, c, o, g, d) bind(c, name='rm_special_ln_erfc_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_ln_erfc
    function c_p_ln_normal_cdf(i, c, o, g, d) bind(c, name='rm_special_ln_normal_cdf_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_ln_normal_cdf
    function c_p_ln_normal_quantile(i, c, o, g, d) bind(c, name='rm_special_ln_normal_quantile_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_ln_normal_quantile
    function c_p_ln_pochhammer(i, c, o, g, d) bind(c, name='rm_special_ln_pochhammer_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_ln_pochhammer
    function c_p_normal_cdf(i, c, o, g, d) bind(c, name='rm_special_normal_cdf_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_normal_cdf
    function c_p_normal_quantile(i, c, o, g, d) bind(c, name='rm_special_normal_quantile_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_normal_quantile
    function c_p_normal_quantile_upper(i, c, o, g, d) bind(c, name='rm_special_normal_quantile_upper_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_normal_quantile_upper
    function c_p_polygamma(n, i, c, o, g, d) bind(c, name='rm_special_polygamma_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      integer(c_int32_t), value :: n
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_polygamma
    function c_p_struve_h0(i, c, o, g, d) bind(c, name='rm_special_struve_h0_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_struve_h0
    function c_p_struve_h1(i, c, o, g, d) bind(c, name='rm_special_struve_h1_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_struve_h1
    function c_p_struve_l0(i, c, o, g, d) bind(c, name='rm_special_struve_l0_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_struve_l0
    function c_p_struve_l1(i, c, o, g, d) bind(c, name='rm_special_struve_l1_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_struve_l1
    function c_p_student_t_cdf(i, c, o, g, d) bind(c, name='rm_special_student_t_cdf_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_student_t_cdf
    function c_p_zetac(i, c, o, g, d) bind(c, name='rm_special_zetac_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_zetac
    function c_p_beta_inc_c(i, c, o, g, d) bind(c, name='rm_special_beta_inc_c_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_beta_inc_c
    function c_p_erfi(i, c, o, g, d) bind(c, name='rm_special_erfi_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_erfi
    function c_p_erf_inv(i, c, o, g, d) bind(c, name='rm_special_erf_inv_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_erf_inv
    function c_p_expint_e1(i, c, o, g, d) bind(c, name='rm_special_expint_e1_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_expint_e1
    function c_p_zeta(i, c, o, g, d) bind(c, name='rm_special_zeta_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_zeta
    function c_p_cos_integral(i, c, o, g, d) bind(c, name='rm_special_cos_integral_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_cos_integral
    function c_p_cosh_integral(i, c, o, g, d) bind(c, name='rm_special_cosh_integral_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_cosh_integral
    function c_p_expint_ei(i, c, o, g, d) bind(c, name='rm_special_expint_ei_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_expint_ei
    function c_p_expint_ei_scaled(i, c, o, g, d) bind(c, name='rm_special_expint_ei_scaled_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_expint_ei_scaled
    function c_p_expint_ein(i, c, o, g, d) bind(c, name='rm_special_expint_ein_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_expint_ein
    function c_p_fermi_dirac(i, c, o, g, d) bind(c, name='rm_special_fermi_dirac_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_fermi_dirac
    function c_p_bose_einstein(i, c, o, g, d) bind(c, name='rm_special_bose_einstein_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_bose_einstein
    function c_p_fresnel_c(i, c, o, g, d) bind(c, name='rm_special_fresnel_c_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_fresnel_c
    function c_p_fresnel_s(i, c, o, g, d) bind(c, name='rm_special_fresnel_s_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_fresnel_s
    function c_u_hyp1f1(a, b, x, out, detail) &
        bind(c, name='rm_special_hyp1f1_u') result(code)
      import :: c_measured, c_measured_out, rm_error_detail, c_int32_t
      type(c_measured), value :: a, b, x
      type(c_measured_out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_u_hyp1f1
    function c_u_hyperu(a, b, x, out, detail) &
        bind(c, name='rm_special_hyperu_u') result(code)
      import :: c_measured, c_measured_out, rm_error_detail, c_int32_t
      type(c_measured), value :: a, b, x
      type(c_measured_out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_u_hyperu
    function c_u_lambert_w0(x, out, detail) &
        bind(c, name='rm_special_lambert_w0_u') result(code)
      import :: c_measured, c_measured_out, rm_error_detail, c_int32_t
      type(c_measured), value :: x
      type(c_measured_out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_u_lambert_w0
    function c_u_lambert_wm1(x, out, detail) &
        bind(c, name='rm_special_lambert_wm1_u') result(code)
      import :: c_measured, c_measured_out, rm_error_detail, c_int32_t
      type(c_measured), value :: x
      type(c_measured_out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_u_lambert_wm1
    function c_p_sin_integral(i, c, o, g, d) bind(c, name='rm_special_sin_integral_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_sin_integral
    function c_p_sinh_integral(i, c, o, g, d) bind(c, name='rm_special_sinh_integral_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_sinh_integral
    function c_p_log_integral(i, c, o, g, d) bind(c, name='rm_special_log_integral_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_log_integral
    function c_p_log_integral_offset(i, c, o, g, d) bind(c, name='rm_special_log_integral_offset_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_log_integral_offset
    function c_p_polylog(i, c, o, g, d) bind(c, name='rm_special_polylog_propagate') result(code)
      import :: c_measured, c_ptr, c_measured_out, c_double, rm_error_detail, c_int32_t
      type(c_measured) :: i(*); type(c_ptr), value :: c; type(c_measured_out) :: o
      real(c_double) :: g(*); type(rm_error_detail) :: d; integer(c_int32_t) :: code
    end function c_p_polylog
    function c_u_wright_omega(x, out, detail) &
        bind(c, name='rm_special_wright_omega_u') result(code)
      import :: c_measured, c_measured_out, rm_error_detail, c_int32_t
      type(c_measured), value :: x
      type(c_measured_out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_u_wright_omega
    function c_u_voigt_profile(x, sigma, gamma, out, detail) &
        bind(c, name='rm_special_voigt_profile_u') result(code)
      import :: c_measured, c_measured_out, rm_error_detail, c_int32_t
      type(c_measured), value :: x, sigma, gamma
      type(c_measured_out) :: out
      type(rm_error_detail), optional :: detail
      integer(c_int32_t) :: code
    end function c_u_voigt_profile
    function c_note_text(note) bind(c, name='rm_special_note_text') result(p)
      import :: c_int32_t, c_ptr
      integer(c_int32_t), value :: note
      type(c_ptr) :: p
    end function c_note_text
  end interface

  ! Bessel functions of real order and Bessel zeros.
  interface rm_bessel_j_nu
    module procedure rm_bessel_j_nu_f64, rm_bessel_j_nu_f32
  end interface rm_bessel_j_nu
  public :: rm_bessel_j_nu, rm_bessel_j_nu_f64, rm_bessel_j_nu_f32
  interface rm_bessel_y_nu
    module procedure rm_bessel_y_nu_f64, rm_bessel_y_nu_f32
  end interface rm_bessel_y_nu
  public :: rm_bessel_y_nu, rm_bessel_y_nu_f64, rm_bessel_y_nu_f32
  interface rm_bessel_i_nu
    module procedure rm_bessel_i_nu_f64, rm_bessel_i_nu_f32
  end interface rm_bessel_i_nu
  public :: rm_bessel_i_nu, rm_bessel_i_nu_f64, rm_bessel_i_nu_f32
  interface rm_bessel_k_nu
    module procedure rm_bessel_k_nu_f64, rm_bessel_k_nu_f32
  end interface rm_bessel_k_nu
  public :: rm_bessel_k_nu, rm_bessel_k_nu_f64, rm_bessel_k_nu_f32
  interface rm_bessel_i_nu_scaled
    module procedure rm_bessel_i_nu_scaled_f64, rm_bessel_i_nu_scaled_f32
  end interface rm_bessel_i_nu_scaled
  public :: rm_bessel_i_nu_scaled, rm_bessel_i_nu_scaled_f64, rm_bessel_i_nu_scaled_f32
  interface rm_bessel_k_nu_scaled
    module procedure rm_bessel_k_nu_scaled_f64, rm_bessel_k_nu_scaled_f32
  end interface rm_bessel_k_nu_scaled
  public :: rm_bessel_k_nu_scaled, rm_bessel_k_nu_scaled_f64, rm_bessel_k_nu_scaled_f32
  interface rm_bessel_jy_nu
    module procedure rm_bessel_jy_nu_f64, rm_bessel_jy_nu_f32
  end interface rm_bessel_jy_nu
  public :: rm_bessel_jy_nu, rm_bessel_jy_nu_f64, rm_bessel_jy_nu_f32
  interface rm_bessel_ik_nu
    module procedure rm_bessel_ik_nu_f64, rm_bessel_ik_nu_f32
  end interface rm_bessel_ik_nu
  public :: rm_bessel_ik_nu, rm_bessel_ik_nu_f64, rm_bessel_ik_nu_f32
  interface rm_bessel_j_zero
    module procedure rm_bessel_j_zero_f64, rm_bessel_j_zero_f32
  end interface rm_bessel_j_zero
  public :: rm_bessel_j_zero, rm_bessel_j_zero_f64, rm_bessel_j_zero_f32
  interface rm_bessel_y_zero
    module procedure rm_bessel_y_zero_f64, rm_bessel_y_zero_f32
  end interface rm_bessel_y_zero
  public :: rm_bessel_y_zero, rm_bessel_y_zero_f64, rm_bessel_y_zero_f32
  interface rm_bessel_j_prime_zero
    module procedure rm_bessel_j_prime_zero_f64, rm_bessel_j_prime_zero_f32
  end interface rm_bessel_j_prime_zero
  public :: rm_bessel_j_prime_zero, rm_bessel_j_prime_zero_f64, rm_bessel_j_prime_zero_f32
  interface rm_bessel_j_zeros
    module procedure rm_bessel_j_zeros_f64, rm_bessel_j_zeros_f32
  end interface rm_bessel_j_zeros
  public :: rm_bessel_j_zeros, rm_bessel_j_zeros_f64, rm_bessel_j_zeros_f32

  ! The measured forms join the generic names of the plain procedures.
  interface rm_gamma; module procedure rm_gamma_u; end interface rm_gamma
  interface rm_ln_gamma; module procedure rm_ln_gamma_u; end interface rm_ln_gamma
  interface rm_digamma; module procedure rm_digamma_u; end interface rm_digamma
  interface rm_trigamma; module procedure rm_trigamma_u; end interface rm_trigamma
  interface rm_erf; module procedure rm_erf_u; end interface rm_erf
  interface rm_erfc; module procedure rm_erfc_u; end interface rm_erfc
  interface rm_erfcx; module procedure rm_erfcx_u; end interface rm_erfcx
  interface rm_dawson; module procedure rm_dawson_u; end interface rm_dawson
  interface rm_beta; module procedure rm_beta_u; end interface rm_beta
  interface rm_ln_beta; module procedure rm_ln_beta_u; end interface rm_ln_beta
  interface rm_gamma_ratio; module procedure rm_gamma_ratio_u; end interface rm_gamma_ratio
  interface rm_pochhammer; module procedure rm_pochhammer_u; end interface rm_pochhammer
  interface rm_gamma_p; module procedure rm_gamma_p_u; end interface rm_gamma_p
  interface rm_gamma_q; module procedure rm_gamma_q_u; end interface rm_gamma_q
  interface rm_gamma_p_inv; module procedure rm_gamma_p_inv_u; end interface rm_gamma_p_inv
  interface rm_gamma_q_inv; module procedure rm_gamma_q_inv_u; end interface rm_gamma_q_inv
  interface rm_beta_inc; module procedure rm_beta_inc_u; end interface rm_beta_inc
  interface rm_beta_inc_inv; module procedure rm_beta_inc_inv_u; end interface rm_beta_inc_inv
  interface rm_sin_integral; module procedure rm_sin_integral_u; end interface rm_sin_integral
  interface rm_sinh_integral; module procedure rm_sinh_integral_u; end interface rm_sinh_integral
  interface rm_log_integral; module procedure rm_log_integral_u; end interface rm_log_integral
  interface rm_log_integral_offset; module procedure rm_log_integral_offset_u; end interface rm_log_integral_offset
  interface rm_polylog; module procedure rm_polylog_u; end interface rm_polylog
  interface rm_fresnel_c; module procedure rm_fresnel_c_u; end interface rm_fresnel_c
  interface rm_fresnel_s; module procedure rm_fresnel_s_u; end interface rm_fresnel_s
  interface rm_cos_integral; module procedure rm_cos_integral_u; end interface rm_cos_integral
  interface rm_cosh_integral; module procedure rm_cosh_integral_u; end interface rm_cosh_integral
  interface rm_expint_ei; module procedure rm_expint_ei_u; end interface rm_expint_ei
  interface rm_expint_ei_scaled; module procedure rm_expint_ei_scaled_u; end interface rm_expint_ei_scaled
  interface rm_expint_ein; module procedure rm_expint_ein_u; end interface rm_expint_ein
  interface rm_fermi_dirac; module procedure rm_fermi_dirac_u; end interface rm_fermi_dirac
  interface rm_bose_einstein; module procedure rm_bose_einstein_u; end interface rm_bose_einstein
  ! measured forms, part 2
  interface rm_binomial; module procedure rm_binomial_u; end interface rm_binomial
  interface rm_binomial_cdf; module procedure rm_binomial_cdf_u; end interface rm_binomial_cdf
  interface rm_log1pexp; module procedure rm_log1pexp_u; end interface rm_log1pexp
  interface rm_logit; module procedure rm_logit_u; end interface rm_logit
  interface rm_expit; module procedure rm_expit_u; end interface rm_expit
  interface rm_sinc; module procedure rm_sinc_u; end interface rm_sinc
  interface rm_exprel; module procedure rm_exprel_u; end interface rm_exprel
  interface rm_xlogy; module procedure rm_xlogy_u; end interface rm_xlogy
  interface rm_dilog; module procedure rm_dilog_u; end interface rm_dilog
  interface rm_dirichlet_eta; module procedure rm_dirichlet_eta_u; end interface rm_dirichlet_eta
  interface rm_erfc_inv; module procedure rm_erfc_inv_u; end interface rm_erfc_inv
  interface rm_expint_en; module procedure rm_expint_en_u; end interface rm_expint_en
  interface rm_f_cdf; module procedure rm_f_cdf_u; end interface rm_f_cdf
  interface rm_f_sf; module procedure rm_f_sf_u; end interface rm_f_sf
  interface rm_hurwitz_zeta; module procedure rm_hurwitz_zeta_u; end interface rm_hurwitz_zeta
  interface rm_ln_binomial; module procedure rm_ln_binomial_u; end interface rm_ln_binomial
  interface rm_ln_erfc; module procedure rm_ln_erfc_u; end interface rm_ln_erfc
  interface rm_ln_normal_cdf; module procedure rm_ln_normal_cdf_u; end interface rm_ln_normal_cdf
  interface rm_ln_normal_quantile; module procedure rm_ln_normal_quantile_u; end interface rm_ln_normal_quantile
  interface rm_ln_pochhammer; module procedure rm_ln_pochhammer_u; end interface rm_ln_pochhammer
  interface rm_normal_cdf; module procedure rm_normal_cdf_u; end interface rm_normal_cdf
  interface rm_normal_quantile; module procedure rm_normal_quantile_u; end interface rm_normal_quantile
  interface rm_normal_quantile_upper; module procedure rm_normal_quantile_upper_u; end interface rm_normal_quantile_upper
  interface rm_polygamma; module procedure rm_polygamma_u; end interface rm_polygamma
  interface rm_struve_h0; module procedure rm_struve_h0_u; end interface rm_struve_h0
  interface rm_struve_h1; module procedure rm_struve_h1_u; end interface rm_struve_h1
  interface rm_struve_l0; module procedure rm_struve_l0_u; end interface rm_struve_l0
  interface rm_struve_l1; module procedure rm_struve_l1_u; end interface rm_struve_l1
  interface rm_student_t_cdf; module procedure rm_student_t_cdf_u; end interface rm_student_t_cdf
  interface rm_zetac; module procedure rm_zetac_u; end interface rm_zetac
  interface rm_beta_inc_c; module procedure rm_beta_inc_c_u; end interface rm_beta_inc_c
  interface rm_erfi; module procedure rm_erfi_u; end interface rm_erfi
  interface rm_erf_inv; module procedure rm_erf_inv_u; end interface rm_erf_inv
  interface rm_expint_e1; module procedure rm_expint_e1_u; end interface rm_expint_e1
  interface rm_zeta; module procedure rm_zeta_u; end interface rm_zeta

contains

  ! Runs one C function with the ending _propagate and fills the result.
  subroutine run_u(f, names, inp, res, status, correlation, detail, fn, fkn, n_lead, k_lead, n2_lead)
    procedure(c_prop_t), optional :: f
    procedure(c_prop_n_t), optional :: fn
    procedure(c_prop_kn_t), optional :: fkn
    integer(c_int32_t), intent(in), optional :: n_lead
    real(c_double), intent(in), optional :: k_lead, n2_lead
    character(len=*), intent(in) :: names(:)
    type(measured), intent(in) :: inp(:)
    type(measured_result), intent(out) :: res
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    type(c_measured) :: cin(size(inp))
    type(c_measured_out) :: cout
    type(rm_error_detail) :: det
    real(c_double) :: grad(3)
    real(c_double), target :: cm(9)
    type(c_ptr) :: cptr
    integer :: n, i, j, pos
    n = size(inp)
    res%n_inputs = n
    cptr = c_null_ptr
    do i = 1, n
      cin(i) = c_measured(inp(i)%value, inp(i)%std_dev)
    end do
    if (present(correlation)) then
      if (size(correlation, 1) /= n .or. size(correlation, 2) /= n) then
        status = rm_invalid_correlation
        return
      end if
      do i = 1, n
        do j = 1, n
          cm((i - 1)*n + j) = correlation(i, j)   ! C reads row-major
        end do
      end do
      cptr = c_loc(cm)
    end if
    det%field(1) = c_null_char
    det%reason(1) = c_null_char
    grad = 0
    if (present(fn)) then
      status = int(fn(n_lead, cin, cptr, cout, grad, det))
    else if (present(fkn)) then
      status = int(fkn(k_lead, n2_lead, cin, cptr, cout, grad, det))
    else
      status = int(f(cin, cptr, cout, grad, det))
    end if
    if (present(detail)) detail = det
    if (status /= 0) return
    res%value = cout%value
    res%std_dev = cout%std_dev
    res%gradient = grad
    res%note_kind = int(iand(cout%note, 255_c_int32_t))
    pos = int(cout%note/256_c_int32_t)
    if (pos >= 1 .and. pos <= n) res%note_input = trim(names(pos))
  end subroutine run_u

  !> The text of the note of a result: empty, near_limit with the input, or unavailable.
  function rm_note_text(res) result(s)
    type(measured_result), intent(in) :: res
    character(len=:), allocatable :: s
    select case (res%note_kind)
    case (rm_note_near_limit)
      if (len_trim(res%note_input) > 0) then
        s = 'near_limit: ' // trim(res%note_input)
      else
        s = 'near_limit: formula seam'
      end if
    case (rm_note_unavailable)
      s = c_to_string(c_note_text(int(rm_note_unavailable, c_int32_t)))
    case default
      s = ''
    end select
  end function rm_note_text

  subroutine rm_gamma_u(x, result, status, correlation, detail)
    type(measured), intent(in) :: x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(c_p_gamma, [character(len=8) :: 'x'], [x], result, status, correlation, detail)
  end subroutine rm_gamma_u

  subroutine rm_ln_gamma_u(x, result, status, correlation, detail)
    type(measured), intent(in) :: x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(c_p_ln_gamma, [character(len=8) :: 'x'], [x], result, status, correlation, detail)
  end subroutine rm_ln_gamma_u

  subroutine rm_digamma_u(x, result, status, correlation, detail)
    type(measured), intent(in) :: x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(c_p_digamma, [character(len=8) :: 'x'], [x], result, status, correlation, detail)
  end subroutine rm_digamma_u

  subroutine rm_trigamma_u(x, result, status, correlation, detail)
    type(measured), intent(in) :: x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(c_p_trigamma, [character(len=8) :: 'x'], [x], result, status, correlation, detail)
  end subroutine rm_trigamma_u

  subroutine rm_erf_u(x, result, status, correlation, detail)
    type(measured), intent(in) :: x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(c_p_erf, [character(len=8) :: 'x'], [x], result, status, correlation, detail)
  end subroutine rm_erf_u

  subroutine rm_erfc_u(x, result, status, correlation, detail)
    type(measured), intent(in) :: x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(c_p_erfc, [character(len=8) :: 'x'], [x], result, status, correlation, detail)
  end subroutine rm_erfc_u

  subroutine rm_erfcx_u(x, result, status, correlation, detail)
    type(measured), intent(in) :: x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(c_p_erfcx, [character(len=8) :: 'x'], [x], result, status, correlation, detail)
  end subroutine rm_erfcx_u

  subroutine rm_dawson_u(x, result, status, correlation, detail)
    type(measured), intent(in) :: x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(c_p_dawson, [character(len=8) :: 'x'], [x], result, status, correlation, detail)
  end subroutine rm_dawson_u

  subroutine rm_beta_u(a, b, result, status, correlation, detail)
    type(measured), intent(in) :: a, b
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(c_p_beta, [character(len=8) :: 'a', 'b'], [a, b], result, status, correlation, detail)
  end subroutine rm_beta_u

  subroutine rm_ln_beta_u(a, b, result, status, correlation, detail)
    type(measured), intent(in) :: a, b
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(c_p_ln_beta, [character(len=8) :: 'a', 'b'], [a, b], result, status, correlation, detail)
  end subroutine rm_ln_beta_u

  subroutine rm_gamma_ratio_u(a, b, result, status, correlation, detail)
    type(measured), intent(in) :: a, b
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(c_p_gamma_ratio, [character(len=8) :: 'a', 'b'], [a, b], result, status, correlation, detail)
  end subroutine rm_gamma_ratio_u

  subroutine rm_pochhammer_u(x, n, result, status, correlation, detail)
    type(measured), intent(in) :: x, n
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(c_p_pochhammer, [character(len=8) :: 'x', 'n'], [x, n], result, status, correlation, detail)
  end subroutine rm_pochhammer_u

  subroutine rm_gamma_p_u(a, x, result, status, correlation, detail)
    type(measured), intent(in) :: a, x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(c_p_gamma_p, [character(len=8) :: 'a', 'x'], [a, x], result, status, correlation, detail)
  end subroutine rm_gamma_p_u

  subroutine rm_gamma_q_u(a, x, result, status, correlation, detail)
    type(measured), intent(in) :: a, x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(c_p_gamma_q, [character(len=8) :: 'a', 'x'], [a, x], result, status, correlation, detail)
  end subroutine rm_gamma_q_u

  subroutine rm_gamma_p_inv_u(a, p, result, status, correlation, detail)
    type(measured), intent(in) :: a, p
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(c_p_gamma_p_inv, [character(len=8) :: 'a', 'p'], [a, p], result, status, correlation, detail)
  end subroutine rm_gamma_p_inv_u

  subroutine rm_gamma_q_inv_u(a, q, result, status, correlation, detail)
    type(measured), intent(in) :: a, q
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(c_p_gamma_q_inv, [character(len=8) :: 'a', 'q'], [a, q], result, status, correlation, detail)
  end subroutine rm_gamma_q_inv_u

  subroutine rm_beta_inc_u(a, b, x, result, status, correlation, detail)
    type(measured), intent(in) :: a, b, x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(c_p_beta_inc, [character(len=8) :: 'a', 'b', 'x'], [a, b, x], result, status, correlation, detail)
  end subroutine rm_beta_inc_u

  subroutine rm_beta_inc_inv_u(a, b, p, result, status, correlation, detail)
    type(measured), intent(in) :: a, b, p
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(c_p_beta_inc_inv, [character(len=8) :: 'a', 'b', 'p'], [a, b, p], result, status, correlation, detail)
  end subroutine rm_beta_inc_inv_u

  function c_to_string(p) result(s)
    type(c_ptr), intent(in) :: p
    character(len=:), allocatable :: s
    character(kind=c_char), pointer :: a(:)
    integer :: i, n
    if (.not. c_associated(p)) then
      s = ''
      return
    end if
    call c_f_pointer(p, a, [256])
    n = 0
    do i = 1, 256
      if (a(i) == c_null_char) exit
      n = i
    end do
    allocate (character(len=n) :: s)
    do i = 1, n
      s(i:i) = a(i)
    end do
  end function c_to_string

  function chars_to_string(a) result(s)
    character(kind=c_char), intent(in) :: a(:)
    character(len=:), allocatable :: s
    integer :: i, n
    n = 0
    do i = 1, size(a)
      if (a(i) == c_null_char) exit
      n = i
    end do
    allocate (character(len=n) :: s)
    do i = 1, n
      s(i:i) = a(i)
    end do
  end function chars_to_string

  !> The kind (1 to 6) of an error code. It is 0 for success.
  function rm_error_kind(code) result(kind)
    integer, intent(in) :: code
    integer :: kind
    kind = int(c_error_kind(int(code, c_int32_t)))
  end function rm_error_kind

  !> The name of the kind of an error code, for example invalid_input.
  function rm_error_kind_name(code) result(s)
    integer, intent(in) :: code
    character(len=:), allocatable :: s
    s = c_to_string(c_error_kind_name(int(code, c_int32_t)))
  end function rm_error_kind_name

  !> The version of the C library.
  function rm_version() result(s)
    character(len=:), allocatable :: s
    s = c_to_string(c_version())
  end function rm_version

  !> One call for a whole column. Each row uses the plain function of the same name. A column of
  !> length 1 is used for every row. value and status have one entry for each row. A bad row has NaN
  !> in value and a status that is not 0 (1 invalid input, 2 no value, 3 no convergence).
  !> call_status is 0, or 1 when the call itself is wrong (unknown name, wrong number of columns,
  !> columns or results of other lengths); then nothing is written.
  !> Bulk call. With the optional stats (set by rm_bulk_stats_init) the statistics of the results are
  !> added to it by the C library; first_row is the row number of x1(1) in the whole file (default 0)
  !> and group_ids has one group number (0 up to the number of groups minus 1) for each row of the
  !> whole file. A call without these arguments is the plain call.
  subroutine rm_call_array(name, value, status, call_status, x1, x2, stats, first_row, group_ids)
    use, intrinsic :: ieee_arithmetic, only: ieee_value, ieee_quiet_nan
    character(len=*), intent(in) :: name
    real(c_double), intent(out), target :: value(:)
    integer(c_int32_t), intent(out), target :: status(:)
    integer, intent(out) :: call_status
    real(c_double), intent(in) :: x1(:)
    real(c_double), intent(in), optional :: x2(:)
    type(rm_bulk_stats), intent(inout), target, optional :: stats
    integer(c_int64_t), intent(in), optional :: first_row
    integer(c_int32_t), intent(in), target, optional :: group_ids(:)
    real(c_double), allocatable, target :: wide1(:), wide2(:)
    type(c_ptr) :: inputs(2), outputs(1)
    type(c_bulk_stats) :: cstats
    integer(c_int32_t) :: id
    integer(c_int64_t) :: first
    integer :: rows, n_inputs, i

    call_status = 1
    n_inputs = 1
    rows = size(x1)
    if (present(x2)) then
      n_inputs = 2
      if (size(x1) == 1) then
        rows = size(x2)
      else if (size(x2) /= 1 .and. size(x2) /= size(x1)) then
        return
      end if
    end if
    if (size(value) /= rows .or. size(status) /= rows) return
    if (c_function_id(trim(name)//c_null_char, id) /= 0) return
    if (c_function_arity(id) /= n_inputs) return
    if (rows == 0) then
      call_status = 0
      return
    end if
    allocate (wide1(rows), wide2(rows))
    wide1 = x1(1)
    if (size(x1) == rows) wide1 = x1
    wide2 = wide1
    if (present(x2)) then
      wide2 = x2(1)
      if (size(x2) == rows) wide2 = x2
    end if
    inputs(1) = c_loc(wide1)
    inputs(2) = c_loc(wide2)
    outputs(1) = c_loc(value)
    if (present(stats)) then
      first = 0_c_int64_t
      if (present(first_row)) first = first_row
      call stats_to_c(stats, group_ids, cstats)
      if (c_call_batch_stats(id, int(rows, c_size_t), first, &
                             int(n_inputs, c_size_t), inputs, outputs(1), status, cstats) /= 0) return
      stats%hist_below = cstats%hist_below
      stats%hist_above = cstats%hist_above
    else if (c_call_batch(id, int(rows, c_size_t), int(n_inputs, c_size_t), inputs, 1_c_size_t, outputs, status) /= 0) then
      return
    end if
    do i = 1, rows
      if (status(i) /= 0) value(i) = ieee_value(1.0_c_double, ieee_quiet_nan)
    end do
    call_status = 0
  end subroutine rm_call_array

  ! The C view of a statistics object (the pointers point into stats and ids).
  subroutine stats_to_c(stats, ids, c)
    type(rm_bulk_stats), intent(inout), target :: stats
    integer(c_int32_t), intent(in), target, optional :: ids(:)
    type(c_bulk_stats), intent(out) :: c
    c%size = int(c_sizeof(c), c_size_t)
    c%summary = c_loc(stats%summary)
    c%n_limits = 0
    c%limits = c_null_ptr
    if (allocated(stats%limits)) then
      c%n_limits = size(stats%limits, kind=c_size_t)
      if (c%n_limits > 0) c%limits = c_loc(stats%limits(1))
    end if
    c%n_bins = 0
    c%bin_counts = c_null_ptr
    if (allocated(stats%bin_counts)) then
      c%n_bins = size(stats%bin_counts, kind=c_size_t)
      if (c%n_bins > 0) c%bin_counts = c_loc(stats%bin_counts(1))
    end if
    c%hist_low = stats%hist_low
    c%hist_high = stats%hist_high
    c%hist_below = stats%hist_below
    c%hist_above = stats%hist_above
    c%n_groups = 0
    c%groups = c_null_ptr
    if (allocated(stats%groups)) then
      c%n_groups = size(stats%groups, kind=c_size_t)
      if (c%n_groups > 0) c%groups = c_loc(stats%groups(1))
    end if
    c%n_group_ids = 0
    c%group_ids = c_null_ptr
    if (present(ids)) then
      c%n_group_ids = size(ids, kind=c_size_t)
      if (c%n_group_ids > 0) c%group_ids = c_loc(ids(1))
    end if
  end subroutine stats_to_c

  !> Sets a statistics object to empty. limits: the limits to count; bins, low, high: a histogram of
  !> bins equal bins over [low, high); groups: the number of groups. Each part is optional.
  subroutine rm_bulk_stats_init(stats, limits, bins, low, high, groups)
    type(rm_bulk_stats), intent(inout), target :: stats
    real(c_double), intent(in), optional :: limits(:)
    integer, intent(in), optional :: bins, groups
    real(c_double), intent(in), optional :: low, high
    integer :: i, code
    type(c_ptr) :: p

    code = c_summary_init(c_loc(stats%summary), 1_c_size_t)
    if (allocated(stats%limits)) deallocate (stats%limits)
    if (allocated(stats%bin_counts)) deallocate (stats%bin_counts)
    if (allocated(stats%groups)) deallocate (stats%groups)
    stats%hist_low = 0
    stats%hist_high = 0
    stats%hist_below = 0
    stats%hist_above = 0
    if (present(limits)) then
      allocate (stats%limits(size(limits)))
      do i = 1, size(limits)
        stats%limits(i) = rm_limit_count(limits(i), 0_c_int64_t, 0_c_int64_t)
      end do
    end if
    if (present(bins)) then
      if (bins > 0) then
        allocate (stats%bin_counts(bins))
        stats%bin_counts = 0
        if (present(low)) stats%hist_low = low
        if (present(high)) stats%hist_high = high
      end if
    end if
    if (present(groups)) then
      if (groups > 0) then
        allocate (stats%groups(groups))
        p = c_loc(stats%groups(1))
        code = c_summary_init(p, int(groups, c_size_t))
      end if
    end if
  end subroutine rm_bulk_stats_init

  !> Joins other into into (both set with the same options). call_status is 0, or 1 when the shapes differ.
  subroutine rm_bulk_stats_merge(into, other, call_status)
    type(rm_bulk_stats), intent(inout), target :: into
    type(rm_bulk_stats), intent(inout), target :: other
    integer, intent(out) :: call_status
    type(c_bulk_stats) :: a, b
    call stats_to_c(into, c=a)
    call stats_to_c(other, c=b)
    call_status = int(c_bulk_stats_merge(a, b))
    if (call_status == 0) then
      into%hist_below = a%hist_below
      into%hist_above = a%hist_above
    end if
  end subroutine rm_bulk_stats_merge

  !> The named numbers of one summary (the summary of stats, or one of stats%groups).
  subroutine rm_summary_get(summary, values, call_status)
    type(rm_summary), intent(in) :: summary
    type(rm_summary_values), intent(out) :: values
    integer, intent(out) :: call_status
    call_status = int(c_summary_values_get(summary, values))
  end subroutine rm_summary_get

  !> The name of the argument that an error names.
  function rm_detail_field(detail) result(s)
    type(rm_error_detail), intent(in) :: detail
    character(len=:), allocatable :: s
    s = chars_to_string(detail%field)
  end function rm_detail_field

  !> The reason text of an error.
  function rm_detail_reason(detail) result(s)
    type(rm_error_detail), intent(in) :: detail
    character(len=:), allocatable :: s
    s = chars_to_string(detail%reason)
  end function rm_detail_reason

  subroutine rm_gamma_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_gamma(x, result, detail)
    else
      code = c_gamma(x, result)
    end if
    status = int(code)
  end subroutine rm_gamma_f64

  subroutine rm_gamma_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_gamma_f32(x, result, detail)
    else
      code = c_gamma_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_gamma_f32

  subroutine rm_ln_gamma_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_ln_gamma(x, result, detail)
    else
      code = c_ln_gamma(x, result)
    end if
    status = int(code)
  end subroutine rm_ln_gamma_f64

  subroutine rm_ln_gamma_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_ln_gamma_f32(x, result, detail)
    else
      code = c_ln_gamma_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_ln_gamma_f32

  subroutine rm_gamma_sign_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_gamma_sign(x, result, detail)
    else
      code = c_gamma_sign(x, result)
    end if
    status = int(code)
  end subroutine rm_gamma_sign_f64

  subroutine rm_gamma_sign_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_gamma_sign_f32(x, result, detail)
    else
      code = c_gamma_sign_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_gamma_sign_f32

  subroutine rm_digamma_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_digamma(x, result, detail)
    else
      code = c_digamma(x, result)
    end if
    status = int(code)
  end subroutine rm_digamma_f64

  subroutine rm_digamma_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_digamma_f32(x, result, detail)
    else
      code = c_digamma_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_digamma_f32

  subroutine rm_trigamma_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_trigamma(x, result, detail)
    else
      code = c_trigamma(x, result)
    end if
    status = int(code)
  end subroutine rm_trigamma_f64

  subroutine rm_trigamma_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_trigamma_f32(x, result, detail)
    else
      code = c_trigamma_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_trigamma_f32

  subroutine rm_erf_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_erf(x, result, detail)
    else
      code = c_erf(x, result)
    end if
    status = int(code)
  end subroutine rm_erf_f64

  subroutine rm_erf_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_erf_f32(x, result, detail)
    else
      code = c_erf_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_erf_f32

  subroutine rm_erfc_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_erfc(x, result, detail)
    else
      code = c_erfc(x, result)
    end if
    status = int(code)
  end subroutine rm_erfc_f64

  subroutine rm_erfc_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_erfc_f32(x, result, detail)
    else
      code = c_erfc_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_erfc_f32

  subroutine rm_erfcx_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_erfcx(x, result, detail)
    else
      code = c_erfcx(x, result)
    end if
    status = int(code)
  end subroutine rm_erfcx_f64

  subroutine rm_erfcx_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_erfcx_f32(x, result, detail)
    else
      code = c_erfcx_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_erfcx_f32

  subroutine rm_dawson_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_dawson(x, result, detail)
    else
      code = c_dawson(x, result)
    end if
    status = int(code)
  end subroutine rm_dawson_f64

  subroutine rm_dawson_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_dawson_f32(x, result, detail)
    else
      code = c_dawson_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_dawson_f32

  subroutine rm_erf_inv_f64(p, result, status, detail)
    real(c_double), intent(in) :: p
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_erf_inv(p, result, detail)
    else
      code = c_erf_inv(p, result)
    end if
    status = int(code)
  end subroutine rm_erf_inv_f64

  subroutine rm_erf_inv_f32(p, result, status, detail)
    real(c_float), intent(in) :: p
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_erf_inv_f32(p, result, detail)
    else
      code = c_erf_inv_f32(p, result)
    end if
    status = int(code)
  end subroutine rm_erf_inv_f32

  subroutine rm_erfc_inv_f64(q, result, status, detail)
    real(c_double), intent(in) :: q
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_erfc_inv(q, result, detail)
    else
      code = c_erfc_inv(q, result)
    end if
    status = int(code)
  end subroutine rm_erfc_inv_f64

  subroutine rm_erfc_inv_f32(q, result, status, detail)
    real(c_float), intent(in) :: q
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_erfc_inv_f32(q, result, detail)
    else
      code = c_erfc_inv_f32(q, result)
    end if
    status = int(code)
  end subroutine rm_erfc_inv_f32

  subroutine rm_beta_f64(a, b, result, status, detail)
    real(c_double), intent(in) :: a
    real(c_double), intent(in) :: b
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_beta(a, b, result, detail)
    else
      code = c_beta(a, b, result)
    end if
    status = int(code)
  end subroutine rm_beta_f64

  subroutine rm_beta_f32(a, b, result, status, detail)
    real(c_float), intent(in) :: a
    real(c_float), intent(in) :: b
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_beta_f32(a, b, result, detail)
    else
      code = c_beta_f32(a, b, result)
    end if
    status = int(code)
  end subroutine rm_beta_f32

  subroutine rm_ln_beta_f64(a, b, result, status, detail)
    real(c_double), intent(in) :: a
    real(c_double), intent(in) :: b
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_ln_beta(a, b, result, detail)
    else
      code = c_ln_beta(a, b, result)
    end if
    status = int(code)
  end subroutine rm_ln_beta_f64

  subroutine rm_ln_beta_f32(a, b, result, status, detail)
    real(c_float), intent(in) :: a
    real(c_float), intent(in) :: b
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_ln_beta_f32(a, b, result, detail)
    else
      code = c_ln_beta_f32(a, b, result)
    end if
    status = int(code)
  end subroutine rm_ln_beta_f32

  subroutine rm_gamma_ratio_f64(a, b, result, status, detail)
    real(c_double), intent(in) :: a
    real(c_double), intent(in) :: b
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_gamma_ratio(a, b, result, detail)
    else
      code = c_gamma_ratio(a, b, result)
    end if
    status = int(code)
  end subroutine rm_gamma_ratio_f64

  subroutine rm_gamma_ratio_f32(a, b, result, status, detail)
    real(c_float), intent(in) :: a
    real(c_float), intent(in) :: b
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_gamma_ratio_f32(a, b, result, detail)
    else
      code = c_gamma_ratio_f32(a, b, result)
    end if
    status = int(code)
  end subroutine rm_gamma_ratio_f32

  subroutine rm_pochhammer_f64(x, n, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(in) :: n
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_pochhammer(x, n, result, detail)
    else
      code = c_pochhammer(x, n, result)
    end if
    status = int(code)
  end subroutine rm_pochhammer_f64

  subroutine rm_pochhammer_f32(x, n, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(in) :: n
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_pochhammer_f32(x, n, result, detail)
    else
      code = c_pochhammer_f32(x, n, result)
    end if
    status = int(code)
  end subroutine rm_pochhammer_f32

  subroutine rm_gamma_p_f64(a, x, result, status, detail)
    real(c_double), intent(in) :: a
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_gamma_p(a, x, result, detail)
    else
      code = c_gamma_p(a, x, result)
    end if
    status = int(code)
  end subroutine rm_gamma_p_f64

  subroutine rm_gamma_p_f32(a, x, result, status, detail)
    real(c_float), intent(in) :: a
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_gamma_p_f32(a, x, result, detail)
    else
      code = c_gamma_p_f32(a, x, result)
    end if
    status = int(code)
  end subroutine rm_gamma_p_f32

  subroutine rm_gamma_q_f64(a, x, result, status, detail)
    real(c_double), intent(in) :: a
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_gamma_q(a, x, result, detail)
    else
      code = c_gamma_q(a, x, result)
    end if
    status = int(code)
  end subroutine rm_gamma_q_f64

  subroutine rm_gamma_q_f32(a, x, result, status, detail)
    real(c_float), intent(in) :: a
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_gamma_q_f32(a, x, result, detail)
    else
      code = c_gamma_q_f32(a, x, result)
    end if
    status = int(code)
  end subroutine rm_gamma_q_f32

  subroutine rm_gamma_p_inv_f64(a, p, result, status, detail)
    real(c_double), intent(in) :: a
    real(c_double), intent(in) :: p
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_gamma_p_inv(a, p, result, detail)
    else
      code = c_gamma_p_inv(a, p, result)
    end if
    status = int(code)
  end subroutine rm_gamma_p_inv_f64

  subroutine rm_gamma_p_inv_f32(a, p, result, status, detail)
    real(c_float), intent(in) :: a
    real(c_float), intent(in) :: p
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_gamma_p_inv_f32(a, p, result, detail)
    else
      code = c_gamma_p_inv_f32(a, p, result)
    end if
    status = int(code)
  end subroutine rm_gamma_p_inv_f32

  subroutine rm_gamma_q_inv_f64(a, q, result, status, detail)
    real(c_double), intent(in) :: a
    real(c_double), intent(in) :: q
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_gamma_q_inv(a, q, result, detail)
    else
      code = c_gamma_q_inv(a, q, result)
    end if
    status = int(code)
  end subroutine rm_gamma_q_inv_f64

  subroutine rm_gamma_q_inv_f32(a, q, result, status, detail)
    real(c_float), intent(in) :: a
    real(c_float), intent(in) :: q
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_gamma_q_inv_f32(a, q, result, detail)
    else
      code = c_gamma_q_inv_f32(a, q, result)
    end if
    status = int(code)
  end subroutine rm_gamma_q_inv_f32

  subroutine rm_beta_inc_f64(a, b, x, result, status, detail)
    real(c_double), intent(in) :: a
    real(c_double), intent(in) :: b
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_beta_inc(a, b, x, result, detail)
    else
      code = c_beta_inc(a, b, x, result)
    end if
    status = int(code)
  end subroutine rm_beta_inc_f64

  subroutine rm_beta_inc_f32(a, b, x, result, status, detail)
    real(c_float), intent(in) :: a
    real(c_float), intent(in) :: b
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_beta_inc_f32(a, b, x, result, detail)
    else
      code = c_beta_inc_f32(a, b, x, result)
    end if
    status = int(code)
  end subroutine rm_beta_inc_f32

  subroutine rm_beta_inc_inv_f64(a, b, p, result, status, detail)
    real(c_double), intent(in) :: a
    real(c_double), intent(in) :: b
    real(c_double), intent(in) :: p
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_beta_inc_inv(a, b, p, result, detail)
    else
      code = c_beta_inc_inv(a, b, p, result)
    end if
    status = int(code)
  end subroutine rm_beta_inc_inv_f64

  subroutine rm_beta_inc_inv_f32(a, b, p, result, status, detail)
    real(c_float), intent(in) :: a
    real(c_float), intent(in) :: b
    real(c_float), intent(in) :: p
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_beta_inc_inv_f32(a, b, p, result, detail)
    else
      code = c_beta_inc_inv_f32(a, b, p, result)
    end if
    status = int(code)
  end subroutine rm_beta_inc_inv_f32

  subroutine rm_erfi_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_erfi(x, result, detail)
    else
      code = c_erfi(x, result)
    end if
    status = int(code)
  end subroutine rm_erfi_f64

  subroutine rm_erfi_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_erfi_f32(x, result, detail)
    else
      code = c_erfi_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_erfi_f32

  subroutine rm_ln_erfc_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_ln_erfc(x, result, detail)
    else
      code = c_ln_erfc(x, result)
    end if
    status = int(code)
  end subroutine rm_ln_erfc_f64

  subroutine rm_ln_erfc_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_ln_erfc_f32(x, result, detail)
    else
      code = c_ln_erfc_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_ln_erfc_f32

  subroutine rm_normal_cdf_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_normal_cdf(x, result, detail)
    else
      code = c_normal_cdf(x, result)
    end if
    status = int(code)
  end subroutine rm_normal_cdf_f64

  subroutine rm_normal_cdf_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_normal_cdf_f32(x, result, detail)
    else
      code = c_normal_cdf_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_normal_cdf_f32

  subroutine rm_ln_normal_cdf_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_ln_normal_cdf(x, result, detail)
    else
      code = c_ln_normal_cdf(x, result)
    end if
    status = int(code)
  end subroutine rm_ln_normal_cdf_f64

  subroutine rm_ln_normal_cdf_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_ln_normal_cdf_f32(x, result, detail)
    else
      code = c_ln_normal_cdf_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_ln_normal_cdf_f32

  subroutine rm_normal_quantile_f64(p, result, status, detail)
    real(c_double), intent(in) :: p
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_normal_quantile(p, result, detail)
    else
      code = c_normal_quantile(p, result)
    end if
    status = int(code)
  end subroutine rm_normal_quantile_f64

  subroutine rm_normal_quantile_f32(p, result, status, detail)
    real(c_float), intent(in) :: p
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_normal_quantile_f32(p, result, detail)
    else
      code = c_normal_quantile_f32(p, result)
    end if
    status = int(code)
  end subroutine rm_normal_quantile_f32

  subroutine rm_normal_quantile_upper_f64(q, result, status, detail)
    real(c_double), intent(in) :: q
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_normal_quantile_upper(q, result, detail)
    else
      code = c_normal_quantile_upper(q, result)
    end if
    status = int(code)
  end subroutine rm_normal_quantile_upper_f64

  subroutine rm_normal_quantile_upper_f32(q, result, status, detail)
    real(c_float), intent(in) :: q
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_normal_quantile_upper_f32(q, result, detail)
    else
      code = c_normal_quantile_upper_f32(q, result)
    end if
    status = int(code)
  end subroutine rm_normal_quantile_upper_f32

  subroutine rm_ln_normal_quantile_f64(ln_p, result, status, detail)
    real(c_double), intent(in) :: ln_p
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_ln_normal_quantile(ln_p, result, detail)
    else
      code = c_ln_normal_quantile(ln_p, result)
    end if
    status = int(code)
  end subroutine rm_ln_normal_quantile_f64

  subroutine rm_ln_normal_quantile_f32(ln_p, result, status, detail)
    real(c_float), intent(in) :: ln_p
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_ln_normal_quantile_f32(ln_p, result, detail)
    else
      code = c_ln_normal_quantile_f32(ln_p, result)
    end if
    status = int(code)
  end subroutine rm_ln_normal_quantile_f32

  subroutine rm_binomial_f64(n, k, result, status, detail)
    real(c_double), intent(in) :: n
    real(c_double), intent(in) :: k
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_binomial(n, k, result, detail)
    else
      code = c_binomial(n, k, result)
    end if
    status = int(code)
  end subroutine rm_binomial_f64

  subroutine rm_binomial_f32(n, k, result, status, detail)
    real(c_float), intent(in) :: n
    real(c_float), intent(in) :: k
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_binomial_f32(n, k, result, detail)
    else
      code = c_binomial_f32(n, k, result)
    end if
    status = int(code)
  end subroutine rm_binomial_f32

  subroutine rm_ln_binomial_f64(n, k, result, status, detail)
    real(c_double), intent(in) :: n
    real(c_double), intent(in) :: k
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_ln_binomial(n, k, result, detail)
    else
      code = c_ln_binomial(n, k, result)
    end if
    status = int(code)
  end subroutine rm_ln_binomial_f64

  subroutine rm_ln_binomial_f32(n, k, result, status, detail)
    real(c_float), intent(in) :: n
    real(c_float), intent(in) :: k
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_ln_binomial_f32(n, k, result, detail)
    else
      code = c_ln_binomial_f32(n, k, result)
    end if
    status = int(code)
  end subroutine rm_ln_binomial_f32

  subroutine rm_ln_pochhammer_f64(x, n, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(in) :: n
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_ln_pochhammer(x, n, result, detail)
    else
      code = c_ln_pochhammer(x, n, result)
    end if
    status = int(code)
  end subroutine rm_ln_pochhammer_f64

  subroutine rm_ln_pochhammer_f32(x, n, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(in) :: n
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_ln_pochhammer_f32(x, n, result, detail)
    else
      code = c_ln_pochhammer_f32(x, n, result)
    end if
    status = int(code)
  end subroutine rm_ln_pochhammer_f32

  subroutine rm_beta_inc_c_f64(a, b, x, result, status, detail)
    real(c_double), intent(in) :: a
    real(c_double), intent(in) :: b
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_beta_inc_c(a, b, x, result, detail)
    else
      code = c_beta_inc_c(a, b, x, result)
    end if
    status = int(code)
  end subroutine rm_beta_inc_c_f64

  subroutine rm_beta_inc_c_f32(a, b, x, result, status, detail)
    real(c_float), intent(in) :: a
    real(c_float), intent(in) :: b
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_beta_inc_c_f32(a, b, x, result, detail)
    else
      code = c_beta_inc_c_f32(a, b, x, result)
    end if
    status = int(code)
  end subroutine rm_beta_inc_c_f32

  subroutine rm_student_t_cdf_f64(df, t, result, status, detail)
    real(c_double), intent(in) :: df
    real(c_double), intent(in) :: t
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_student_t_cdf(df, t, result, detail)
    else
      code = c_student_t_cdf(df, t, result)
    end if
    status = int(code)
  end subroutine rm_student_t_cdf_f64

  subroutine rm_student_t_cdf_f32(df, t, result, status, detail)
    real(c_float), intent(in) :: df
    real(c_float), intent(in) :: t
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_student_t_cdf_f32(df, t, result, detail)
    else
      code = c_student_t_cdf_f32(df, t, result)
    end if
    status = int(code)
  end subroutine rm_student_t_cdf_f32

  subroutine rm_f_cdf_f64(d1, d2, x, result, status, detail)
    real(c_double), intent(in) :: d1
    real(c_double), intent(in) :: d2
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_f_cdf(d1, d2, x, result, detail)
    else
      code = c_f_cdf(d1, d2, x, result)
    end if
    status = int(code)
  end subroutine rm_f_cdf_f64

  subroutine rm_f_cdf_f32(d1, d2, x, result, status, detail)
    real(c_float), intent(in) :: d1
    real(c_float), intent(in) :: d2
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_f_cdf_f32(d1, d2, x, result, detail)
    else
      code = c_f_cdf_f32(d1, d2, x, result)
    end if
    status = int(code)
  end subroutine rm_f_cdf_f32

  subroutine rm_f_sf_f64(d1, d2, x, result, status, detail)
    real(c_double), intent(in) :: d1
    real(c_double), intent(in) :: d2
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_f_sf(d1, d2, x, result, detail)
    else
      code = c_f_sf(d1, d2, x, result)
    end if
    status = int(code)
  end subroutine rm_f_sf_f64

  subroutine rm_f_sf_f32(d1, d2, x, result, status, detail)
    real(c_float), intent(in) :: d1
    real(c_float), intent(in) :: d2
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_f_sf_f32(d1, d2, x, result, detail)
    else
      code = c_f_sf_f32(d1, d2, x, result)
    end if
    status = int(code)
  end subroutine rm_f_sf_f32

  subroutine rm_binomial_cdf_f64(k, n, p, result, status, detail)
    real(c_double), intent(in) :: k
    real(c_double), intent(in) :: n
    real(c_double), intent(in) :: p
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_binomial_cdf(k, n, p, result, detail)
    else
      code = c_binomial_cdf(k, n, p, result)
    end if
    status = int(code)
  end subroutine rm_binomial_cdf_f64

  subroutine rm_binomial_cdf_f32(k, n, p, result, status, detail)
    real(c_float), intent(in) :: k
    real(c_float), intent(in) :: n
    real(c_float), intent(in) :: p
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_binomial_cdf_f32(k, n, p, result, detail)
    else
      code = c_binomial_cdf_f32(k, n, p, result)
    end if
    status = int(code)
  end subroutine rm_binomial_cdf_f32

  subroutine rm_chi2_cdf_f64(x, k, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(in) :: k
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_chi2_cdf(x, k, result, detail)
    else
      code = c_chi2_cdf(x, k, result)
    end if
    status = int(code)
  end subroutine rm_chi2_cdf_f64

  subroutine rm_chi2_cdf_f32(x, k, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(in) :: k
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_chi2_cdf_f32(x, k, result, detail)
    else
      code = c_chi2_cdf_f32(x, k, result)
    end if
    status = int(code)
  end subroutine rm_chi2_cdf_f32

  subroutine rm_chi2_sf_f64(x, k, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(in) :: k
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_chi2_sf(x, k, result, detail)
    else
      code = c_chi2_sf(x, k, result)
    end if
    status = int(code)
  end subroutine rm_chi2_sf_f64

  subroutine rm_chi2_sf_f32(x, k, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(in) :: k
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_chi2_sf_f32(x, k, result, detail)
    else
      code = c_chi2_sf_f32(x, k, result)
    end if
    status = int(code)
  end subroutine rm_chi2_sf_f32

  subroutine rm_chi_square_quantile_f64(p, k, result, status, detail)
    real(c_double), intent(in) :: p
    real(c_double), intent(in) :: k
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_chi_square_quantile(p, k, result, detail)
    else
      code = c_chi_square_quantile(p, k, result)
    end if
    status = int(code)
  end subroutine rm_chi_square_quantile_f64

  subroutine rm_chi_square_quantile_f32(p, k, result, status, detail)
    real(c_float), intent(in) :: p
    real(c_float), intent(in) :: k
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_chi_square_quantile_f32(p, k, result, detail)
    else
      code = c_chi_square_quantile_f32(p, k, result)
    end if
    status = int(code)
  end subroutine rm_chi_square_quantile_f32

  subroutine rm_chi_square_quantile_upper_f64(q, k, result, status, detail)
    real(c_double), intent(in) :: q
    real(c_double), intent(in) :: k
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_chi_square_quantile_upper(q, k, result, detail)
    else
      code = c_chi_square_quantile_upper(q, k, result)
    end if
    status = int(code)
  end subroutine rm_chi_square_quantile_upper_f64

  subroutine rm_chi_square_quantile_upper_f32(q, k, result, status, detail)
    real(c_float), intent(in) :: q
    real(c_float), intent(in) :: k
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_chi_square_quantile_upper_f32(q, k, result, detail)
    else
      code = c_chi_square_quantile_upper_f32(q, k, result)
    end if
    status = int(code)
  end subroutine rm_chi_square_quantile_upper_f32

  subroutine rm_poisson_cdf_f64(k, mean, result, status, detail)
    real(c_double), intent(in) :: k
    real(c_double), intent(in) :: mean
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_poisson_cdf(k, mean, result, detail)
    else
      code = c_poisson_cdf(k, mean, result)
    end if
    status = int(code)
  end subroutine rm_poisson_cdf_f64

  subroutine rm_poisson_cdf_f32(k, mean, result, status, detail)
    real(c_float), intent(in) :: k
    real(c_float), intent(in) :: mean
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_poisson_cdf_f32(k, mean, result, detail)
    else
      code = c_poisson_cdf_f32(k, mean, result)
    end if
    status = int(code)
  end subroutine rm_poisson_cdf_f32

  subroutine rm_poisson_sf_f64(k, mean, result, status, detail)
    real(c_double), intent(in) :: k
    real(c_double), intent(in) :: mean
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_poisson_sf(k, mean, result, detail)
    else
      code = c_poisson_sf(k, mean, result)
    end if
    status = int(code)
  end subroutine rm_poisson_sf_f64

  subroutine rm_poisson_sf_f32(k, mean, result, status, detail)
    real(c_float), intent(in) :: k
    real(c_float), intent(in) :: mean
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_poisson_sf_f32(k, mean, result, detail)
    else
      code = c_poisson_sf_f32(k, mean, result)
    end if
    status = int(code)
  end subroutine rm_poisson_sf_f32

  subroutine rm_student_t_sf_f64(t, df, result, status, detail)
    real(c_double), intent(in) :: t
    real(c_double), intent(in) :: df
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_student_t_sf(t, df, result, detail)
    else
      code = c_student_t_sf(t, df, result)
    end if
    status = int(code)
  end subroutine rm_student_t_sf_f64

  subroutine rm_student_t_sf_f32(t, df, result, status, detail)
    real(c_float), intent(in) :: t
    real(c_float), intent(in) :: df
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_student_t_sf_f32(t, df, result, detail)
    else
      code = c_student_t_sf_f32(t, df, result)
    end if
    status = int(code)
  end subroutine rm_student_t_sf_f32

  subroutine rm_student_t_ppf_f64(p, df, result, status, detail)
    real(c_double), intent(in) :: p
    real(c_double), intent(in) :: df
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_student_t_ppf(p, df, result, detail)
    else
      code = c_student_t_ppf(p, df, result)
    end if
    status = int(code)
  end subroutine rm_student_t_ppf_f64

  subroutine rm_student_t_ppf_f32(p, df, result, status, detail)
    real(c_float), intent(in) :: p
    real(c_float), intent(in) :: df
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_student_t_ppf_f32(p, df, result, detail)
    else
      code = c_student_t_ppf_f32(p, df, result)
    end if
    status = int(code)
  end subroutine rm_student_t_ppf_f32

  subroutine rm_student_t_two_sided_quantile_f64(confidence, df, result, status, detail)
    real(c_double), intent(in) :: confidence
    real(c_double), intent(in) :: df
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_student_t_two_sided_quantile(confidence, df, result, detail)
    else
      code = c_student_t_two_sided_quantile(confidence, df, result)
    end if
    status = int(code)
  end subroutine rm_student_t_two_sided_quantile_f64

  subroutine rm_student_t_two_sided_quantile_f32(confidence, df, result, status, detail)
    real(c_float), intent(in) :: confidence
    real(c_float), intent(in) :: df
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_student_t_two_sided_quantile_f32(confidence, df, result, detail)
    else
      code = c_student_t_two_sided_quantile_f32(confidence, df, result)
    end if
    status = int(code)
  end subroutine rm_student_t_two_sided_quantile_f32

  subroutine rm_gamma_dist_cdf_f64(x, shape, scale, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(in) :: shape
    real(c_double), intent(in) :: scale
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_gamma_dist_cdf(x, shape, scale, result, detail)
    else
      code = c_gamma_dist_cdf(x, shape, scale, result)
    end if
    status = int(code)
  end subroutine rm_gamma_dist_cdf_f64

  subroutine rm_gamma_dist_cdf_f32(x, shape, scale, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(in) :: shape
    real(c_float), intent(in) :: scale
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_gamma_dist_cdf_f32(x, shape, scale, result, detail)
    else
      code = c_gamma_dist_cdf_f32(x, shape, scale, result)
    end if
    status = int(code)
  end subroutine rm_gamma_dist_cdf_f32

  subroutine rm_gamma_dist_sf_f64(x, shape, scale, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(in) :: shape
    real(c_double), intent(in) :: scale
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_gamma_dist_sf(x, shape, scale, result, detail)
    else
      code = c_gamma_dist_sf(x, shape, scale, result)
    end if
    status = int(code)
  end subroutine rm_gamma_dist_sf_f64

  subroutine rm_gamma_dist_sf_f32(x, shape, scale, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(in) :: shape
    real(c_float), intent(in) :: scale
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_gamma_dist_sf_f32(x, shape, scale, result, detail)
    else
      code = c_gamma_dist_sf_f32(x, shape, scale, result)
    end if
    status = int(code)
  end subroutine rm_gamma_dist_sf_f32

  subroutine rm_gamma_dist_quantile_f64(p, shape, scale, result, status, detail)
    real(c_double), intent(in) :: p
    real(c_double), intent(in) :: shape
    real(c_double), intent(in) :: scale
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_gamma_dist_quantile(p, shape, scale, result, detail)
    else
      code = c_gamma_dist_quantile(p, shape, scale, result)
    end if
    status = int(code)
  end subroutine rm_gamma_dist_quantile_f64

  subroutine rm_gamma_dist_quantile_f32(p, shape, scale, result, status, detail)
    real(c_float), intent(in) :: p
    real(c_float), intent(in) :: shape
    real(c_float), intent(in) :: scale
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_gamma_dist_quantile_f32(p, shape, scale, result, detail)
    else
      code = c_gamma_dist_quantile_f32(p, shape, scale, result)
    end if
    status = int(code)
  end subroutine rm_gamma_dist_quantile_f32

  subroutine rm_f_quantile_f64(p, d1, d2, result, status, detail)
    real(c_double), intent(in) :: p
    real(c_double), intent(in) :: d1
    real(c_double), intent(in) :: d2
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_f_quantile(p, d1, d2, result, detail)
    else
      code = c_f_quantile(p, d1, d2, result)
    end if
    status = int(code)
  end subroutine rm_f_quantile_f64

  subroutine rm_f_quantile_f32(p, d1, d2, result, status, detail)
    real(c_float), intent(in) :: p
    real(c_float), intent(in) :: d1
    real(c_float), intent(in) :: d2
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_f_quantile_f32(p, d1, d2, result, detail)
    else
      code = c_f_quantile_f32(p, d1, d2, result)
    end if
    status = int(code)
  end subroutine rm_f_quantile_f32

  subroutine rm_f_quantile_upper_f64(q, d1, d2, result, status, detail)
    real(c_double), intent(in) :: q
    real(c_double), intent(in) :: d1
    real(c_double), intent(in) :: d2
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_f_quantile_upper(q, d1, d2, result, detail)
    else
      code = c_f_quantile_upper(q, d1, d2, result)
    end if
    status = int(code)
  end subroutine rm_f_quantile_upper_f64

  subroutine rm_f_quantile_upper_f32(q, d1, d2, result, status, detail)
    real(c_float), intent(in) :: q
    real(c_float), intent(in) :: d1
    real(c_float), intent(in) :: d2
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_f_quantile_upper_f32(q, d1, d2, result, detail)
    else
      code = c_f_quantile_upper_f32(q, d1, d2, result)
    end if
    status = int(code)
  end subroutine rm_f_quantile_upper_f32

  subroutine rm_binomial_sf_f64(k, n, p, result, status, detail)
    real(c_double), intent(in) :: k
    real(c_double), intent(in) :: n
    real(c_double), intent(in) :: p
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_binomial_sf(k, n, p, result, detail)
    else
      code = c_binomial_sf(k, n, p, result)
    end if
    status = int(code)
  end subroutine rm_binomial_sf_f64

  subroutine rm_binomial_sf_f32(k, n, p, result, status, detail)
    real(c_float), intent(in) :: k
    real(c_float), intent(in) :: n
    real(c_float), intent(in) :: p
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_binomial_sf_f32(k, n, p, result, detail)
    else
      code = c_binomial_sf_f32(k, n, p, result)
    end if
    status = int(code)
  end subroutine rm_binomial_sf_f32

  subroutine rm_neg_binomial_cdf_f64(k, r, p, result, status, detail)
    real(c_double), intent(in) :: k
    real(c_double), intent(in) :: r
    real(c_double), intent(in) :: p
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_neg_binomial_cdf(k, r, p, result, detail)
    else
      code = c_neg_binomial_cdf(k, r, p, result)
    end if
    status = int(code)
  end subroutine rm_neg_binomial_cdf_f64

  subroutine rm_neg_binomial_cdf_f32(k, r, p, result, status, detail)
    real(c_float), intent(in) :: k
    real(c_float), intent(in) :: r
    real(c_float), intent(in) :: p
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_neg_binomial_cdf_f32(k, r, p, result, detail)
    else
      code = c_neg_binomial_cdf_f32(k, r, p, result)
    end if
    status = int(code)
  end subroutine rm_neg_binomial_cdf_f32

  subroutine rm_expint_en_f64(n, x, result, status, detail)
    integer(c_int32_t), intent(in) :: n
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (n < 0) then
      status = rm_invalid_input + 256 * 1
      return
    end if
    if (present(detail)) then
      code = c_expint_en(n, x, result, detail)
    else
      code = c_expint_en(n, x, result)
    end if
    status = int(code)
  end subroutine rm_expint_en_f64

  subroutine rm_expint_en_f32(n, x, result, status, detail)
    integer(c_int32_t), intent(in) :: n
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (n < 0) then
      status = rm_invalid_input + 256 * 1
      return
    end if
    if (present(detail)) then
      code = c_expint_en_f32(n, x, result, detail)
    else
      code = c_expint_en_f32(n, x, result)
    end if
    status = int(code)
  end subroutine rm_expint_en_f32

  subroutine rm_expint_e1_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_expint_e1(x, result, detail)
    else
      code = c_expint_e1(x, result)
    end if
    status = int(code)
  end subroutine rm_expint_e1_f64

  subroutine rm_expint_e1_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_expint_e1_f32(x, result, detail)
    else
      code = c_expint_e1_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_expint_e1_f32

  subroutine rm_polygamma_f64(n, x, result, status, detail)
    integer(c_int32_t), intent(in) :: n
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (n < 0) then
      status = rm_invalid_input + 256 * 1
      return
    end if
    if (present(detail)) then
      code = c_polygamma(n, x, result, detail)
    else
      code = c_polygamma(n, x, result)
    end if
    status = int(code)
  end subroutine rm_polygamma_f64

  subroutine rm_polygamma_f32(n, x, result, status, detail)
    integer(c_int32_t), intent(in) :: n
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (n < 0) then
      status = rm_invalid_input + 256 * 1
      return
    end if
    if (present(detail)) then
      code = c_polygamma_f32(n, x, result, detail)
    else
      code = c_polygamma_f32(n, x, result)
    end if
    status = int(code)
  end subroutine rm_polygamma_f32

  subroutine rm_hurwitz_zeta_f64(s, q, result, status, detail)
    real(c_double), intent(in) :: s
    real(c_double), intent(in) :: q
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_hurwitz_zeta(s, q, result, detail)
    else
      code = c_hurwitz_zeta(s, q, result)
    end if
    status = int(code)
  end subroutine rm_hurwitz_zeta_f64

  subroutine rm_hurwitz_zeta_f32(s, q, result, status, detail)
    real(c_float), intent(in) :: s
    real(c_float), intent(in) :: q
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_hurwitz_zeta_f32(s, q, result, detail)
    else
      code = c_hurwitz_zeta_f32(s, q, result)
    end if
    status = int(code)
  end subroutine rm_hurwitz_zeta_f32

  subroutine rm_zeta_f64(s, result, status, detail)
    real(c_double), intent(in) :: s
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_zeta(s, result, detail)
    else
      code = c_zeta(s, result)
    end if
    status = int(code)
  end subroutine rm_zeta_f64

  subroutine rm_zeta_f32(s, result, status, detail)
    real(c_float), intent(in) :: s
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_zeta_f32(s, result, detail)
    else
      code = c_zeta_f32(s, result)
    end if
    status = int(code)
  end subroutine rm_zeta_f32

  subroutine rm_zetac_f64(s, result, status, detail)
    real(c_double), intent(in) :: s
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_zetac(s, result, detail)
    else
      code = c_zetac(s, result)
    end if
    status = int(code)
  end subroutine rm_zetac_f64

  subroutine rm_zetac_f32(s, result, status, detail)
    real(c_float), intent(in) :: s
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_zetac_f32(s, result, detail)
    else
      code = c_zetac_f32(s, result)
    end if
    status = int(code)
  end subroutine rm_zetac_f32

  subroutine rm_dilog_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_dilog(x, result, detail)
    else
      code = c_dilog(x, result)
    end if
    status = int(code)
  end subroutine rm_dilog_f64

  subroutine rm_dilog_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_dilog_f32(x, result, detail)
    else
      code = c_dilog_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_dilog_f32

  subroutine rm_dirichlet_eta_f64(s, result, status, detail)
    real(c_double), intent(in) :: s
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_dirichlet_eta(s, result, detail)
    else
      code = c_dirichlet_eta(s, result)
    end if
    status = int(code)
  end subroutine rm_dirichlet_eta_f64

  subroutine rm_dirichlet_eta_f32(s, result, status, detail)
    real(c_float), intent(in) :: s
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_dirichlet_eta_f32(s, result, detail)
    else
      code = c_dirichlet_eta_f32(s, result)
    end if
    status = int(code)
  end subroutine rm_dirichlet_eta_f32

  subroutine rm_struve_h0_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_struve_h0(x, result, detail)
    else
      code = c_struve_h0(x, result)
    end if
    status = int(code)
  end subroutine rm_struve_h0_f64

  subroutine rm_struve_h0_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_struve_h0_f32(x, result, detail)
    else
      code = c_struve_h0_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_struve_h0_f32

  subroutine rm_struve_h1_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_struve_h1(x, result, detail)
    else
      code = c_struve_h1(x, result)
    end if
    status = int(code)
  end subroutine rm_struve_h1_f64

  subroutine rm_struve_h1_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_struve_h1_f32(x, result, detail)
    else
      code = c_struve_h1_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_struve_h1_f32

  subroutine rm_struve_l0_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_struve_l0(x, result, detail)
    else
      code = c_struve_l0(x, result)
    end if
    status = int(code)
  end subroutine rm_struve_l0_f64

  subroutine rm_struve_l0_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_struve_l0_f32(x, result, detail)
    else
      code = c_struve_l0_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_struve_l0_f32

  subroutine rm_struve_l1_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_struve_l1(x, result, detail)
    else
      code = c_struve_l1(x, result)
    end if
    status = int(code)
  end subroutine rm_struve_l1_f64

  subroutine rm_struve_l1_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_struve_l1_f32(x, result, detail)
    else
      code = c_struve_l1_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_struve_l1_f32

  subroutine rm_bessel_j_nu_f64(nu, x, result, status, detail)
    real(c_double), intent(in) :: nu, x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    result = 0
    status = int(c_bessel_j_nu(nu, x, result, detail))
  end subroutine rm_bessel_j_nu_f64

  subroutine rm_bessel_j_nu_f32(nu, x, result, status, detail)
    real(c_float), intent(in) :: nu, x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    result = 0
    status = int(c_bessel_j_nu_f32(nu, x, result, detail))
  end subroutine rm_bessel_j_nu_f32

  subroutine rm_bessel_y_nu_f64(nu, x, result, status, detail)
    real(c_double), intent(in) :: nu, x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    result = 0
    status = int(c_bessel_y_nu(nu, x, result, detail))
  end subroutine rm_bessel_y_nu_f64

  subroutine rm_bessel_y_nu_f32(nu, x, result, status, detail)
    real(c_float), intent(in) :: nu, x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    result = 0
    status = int(c_bessel_y_nu_f32(nu, x, result, detail))
  end subroutine rm_bessel_y_nu_f32

  subroutine rm_bessel_i_nu_f64(nu, x, result, status, detail)
    real(c_double), intent(in) :: nu, x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    result = 0
    status = int(c_bessel_i_nu(nu, x, result, detail))
  end subroutine rm_bessel_i_nu_f64

  subroutine rm_bessel_i_nu_f32(nu, x, result, status, detail)
    real(c_float), intent(in) :: nu, x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    result = 0
    status = int(c_bessel_i_nu_f32(nu, x, result, detail))
  end subroutine rm_bessel_i_nu_f32

  subroutine rm_bessel_k_nu_f64(nu, x, result, status, detail)
    real(c_double), intent(in) :: nu, x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    result = 0
    status = int(c_bessel_k_nu(nu, x, result, detail))
  end subroutine rm_bessel_k_nu_f64

  subroutine rm_bessel_k_nu_f32(nu, x, result, status, detail)
    real(c_float), intent(in) :: nu, x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    result = 0
    status = int(c_bessel_k_nu_f32(nu, x, result, detail))
  end subroutine rm_bessel_k_nu_f32

  subroutine rm_bessel_i_nu_scaled_f64(nu, x, result, status, detail)
    real(c_double), intent(in) :: nu, x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    result = 0
    status = int(c_bessel_i_nu_scaled(nu, x, result, detail))
  end subroutine rm_bessel_i_nu_scaled_f64

  subroutine rm_bessel_i_nu_scaled_f32(nu, x, result, status, detail)
    real(c_float), intent(in) :: nu, x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    result = 0
    status = int(c_bessel_i_nu_scaled_f32(nu, x, result, detail))
  end subroutine rm_bessel_i_nu_scaled_f32

  subroutine rm_bessel_k_nu_scaled_f64(nu, x, result, status, detail)
    real(c_double), intent(in) :: nu, x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    result = 0
    status = int(c_bessel_k_nu_scaled(nu, x, result, detail))
  end subroutine rm_bessel_k_nu_scaled_f64

  subroutine rm_bessel_k_nu_scaled_f32(nu, x, result, status, detail)
    real(c_float), intent(in) :: nu, x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    result = 0
    status = int(c_bessel_k_nu_scaled_f32(nu, x, result, detail))
  end subroutine rm_bessel_k_nu_scaled_f32

  subroutine rm_bessel_jy_nu_f64(nu, x, first, second, status, detail)
    real(c_double), intent(in) :: nu, x
    real(c_double), intent(out) :: first, second
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    first = 0
    second = 0
    status = int(c_bessel_jy_nu(nu, x, first, second, detail))
  end subroutine rm_bessel_jy_nu_f64

  subroutine rm_bessel_jy_nu_f32(nu, x, first, second, status, detail)
    real(c_float), intent(in) :: nu, x
    real(c_float), intent(out) :: first, second
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    first = 0
    second = 0
    status = int(c_bessel_jy_nu_f32(nu, x, first, second, detail))
  end subroutine rm_bessel_jy_nu_f32

  subroutine rm_bessel_ik_nu_f64(nu, x, first, second, status, detail)
    real(c_double), intent(in) :: nu, x
    real(c_double), intent(out) :: first, second
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    first = 0
    second = 0
    status = int(c_bessel_ik_nu(nu, x, first, second, detail))
  end subroutine rm_bessel_ik_nu_f64

  subroutine rm_bessel_ik_nu_f32(nu, x, first, second, status, detail)
    real(c_float), intent(in) :: nu, x
    real(c_float), intent(out) :: first, second
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    first = 0
    second = 0
    status = int(c_bessel_ik_nu_f32(nu, x, first, second, detail))
  end subroutine rm_bessel_ik_nu_f32

  subroutine rm_bessel_j_zero_f64(n, k, result, status, detail)
    integer, intent(in) :: n, k
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    result = 0
    status = int(c_bessel_j_zero(int(n, c_int32_t), int(k, c_int32_t), result, detail))
  end subroutine rm_bessel_j_zero_f64

  subroutine rm_bessel_j_zero_f32(n, k, result, status, detail)
    integer, intent(in) :: n, k
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    result = 0
    status = int(c_bessel_j_zero_f32(int(n, c_int32_t), int(k, c_int32_t), result, detail))
  end subroutine rm_bessel_j_zero_f32

  subroutine rm_bessel_y_zero_f64(n, k, result, status, detail)
    integer, intent(in) :: n, k
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    result = 0
    status = int(c_bessel_y_zero(int(n, c_int32_t), int(k, c_int32_t), result, detail))
  end subroutine rm_bessel_y_zero_f64

  subroutine rm_bessel_y_zero_f32(n, k, result, status, detail)
    integer, intent(in) :: n, k
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    result = 0
    status = int(c_bessel_y_zero_f32(int(n, c_int32_t), int(k, c_int32_t), result, detail))
  end subroutine rm_bessel_y_zero_f32

  subroutine rm_bessel_j_prime_zero_f64(n, k, result, status, detail)
    integer, intent(in) :: n, k
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    result = 0
    status = int(c_bessel_j_prime_zero(int(n, c_int32_t), int(k, c_int32_t), result, detail))
  end subroutine rm_bessel_j_prime_zero_f64

  subroutine rm_bessel_j_prime_zero_f32(n, k, result, status, detail)
    integer, intent(in) :: n, k
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    result = 0
    status = int(c_bessel_j_prime_zero_f32(int(n, c_int32_t), int(k, c_int32_t), result, detail))
  end subroutine rm_bessel_j_prime_zero_f32

  subroutine rm_bessel_j_zeros_f64(n, result, status, detail)
    integer, intent(in) :: n
    real(c_double), intent(out) :: result(:)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    result = 0
    status = int(c_bessel_j_zeros(int(n, c_int32_t), result, int(size(result), c_int64_t), detail))
  end subroutine rm_bessel_j_zeros_f64

  subroutine rm_bessel_j_zeros_f32(n, result, status, detail)
    integer, intent(in) :: n
    real(c_float), intent(out) :: result(:)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    result = 0
    status = int(c_bessel_j_zeros_f32(int(n, c_int32_t), result, int(size(result), c_int64_t), detail))
  end subroutine rm_bessel_j_zeros_f32

  subroutine rm_airy_ai_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_airy_ai(x, result, detail)
    else
      code = c_airy_ai(x, result)
    end if
    status = int(code)
  end subroutine rm_airy_ai_f64

  subroutine rm_airy_ai_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_airy_ai_f32(x, result, detail)
    else
      code = c_airy_ai_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_airy_ai_f32

  subroutine rm_airy_aip_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_airy_aip(x, result, detail)
    else
      code = c_airy_aip(x, result)
    end if
    status = int(code)
  end subroutine rm_airy_aip_f64

  subroutine rm_airy_aip_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_airy_aip_f32(x, result, detail)
    else
      code = c_airy_aip_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_airy_aip_f32

  subroutine rm_airy_bi_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_airy_bi(x, result, detail)
    else
      code = c_airy_bi(x, result)
    end if
    status = int(code)
  end subroutine rm_airy_bi_f64

  subroutine rm_airy_bi_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_airy_bi_f32(x, result, detail)
    else
      code = c_airy_bi_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_airy_bi_f32

  subroutine rm_airy_bip_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_airy_bip(x, result, detail)
    else
      code = c_airy_bip(x, result)
    end if
    status = int(code)
  end subroutine rm_airy_bip_f64

  subroutine rm_airy_bip_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_airy_bip_f32(x, result, detail)
    else
      code = c_airy_bip_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_airy_bip_f32

  subroutine rm_airy_aie_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_airy_aie(x, result, detail)
    else
      code = c_airy_aie(x, result)
    end if
    status = int(code)
  end subroutine rm_airy_aie_f64

  subroutine rm_airy_aie_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_airy_aie_f32(x, result, detail)
    else
      code = c_airy_aie_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_airy_aie_f32

  subroutine rm_airy_aipe_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_airy_aipe(x, result, detail)
    else
      code = c_airy_aipe(x, result)
    end if
    status = int(code)
  end subroutine rm_airy_aipe_f64

  subroutine rm_airy_aipe_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_airy_aipe_f32(x, result, detail)
    else
      code = c_airy_aipe_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_airy_aipe_f32

  subroutine rm_airy_bie_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_airy_bie(x, result, detail)
    else
      code = c_airy_bie(x, result)
    end if
    status = int(code)
  end subroutine rm_airy_bie_f64

  subroutine rm_airy_bie_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_airy_bie_f32(x, result, detail)
    else
      code = c_airy_bie_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_airy_bie_f32

  subroutine rm_airy_bipe_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_airy_bipe(x, result, detail)
    else
      code = c_airy_bipe(x, result)
    end if
    status = int(code)
  end subroutine rm_airy_bipe_f64

  subroutine rm_airy_bipe_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_airy_bipe_f32(x, result, detail)
    else
      code = c_airy_bipe_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_airy_bipe_f32

  subroutine rm_bessel_j0_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_j0(x, result, detail)
    else
      code = c_bessel_j0(x, result)
    end if
    status = int(code)
  end subroutine rm_bessel_j0_f64

  subroutine rm_bessel_j0_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_j0_f32(x, result, detail)
    else
      code = c_bessel_j0_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_bessel_j0_f32

  subroutine rm_bessel_j1_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_j1(x, result, detail)
    else
      code = c_bessel_j1(x, result)
    end if
    status = int(code)
  end subroutine rm_bessel_j1_f64

  subroutine rm_bessel_j1_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_j1_f32(x, result, detail)
    else
      code = c_bessel_j1_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_bessel_j1_f32

  subroutine rm_bessel_y0_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_y0(x, result, detail)
    else
      code = c_bessel_y0(x, result)
    end if
    status = int(code)
  end subroutine rm_bessel_y0_f64

  subroutine rm_bessel_y0_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_y0_f32(x, result, detail)
    else
      code = c_bessel_y0_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_bessel_y0_f32

  subroutine rm_bessel_y1_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_y1(x, result, detail)
    else
      code = c_bessel_y1(x, result)
    end if
    status = int(code)
  end subroutine rm_bessel_y1_f64

  subroutine rm_bessel_y1_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_y1_f32(x, result, detail)
    else
      code = c_bessel_y1_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_bessel_y1_f32

  subroutine rm_bessel_i0_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_i0(x, result, detail)
    else
      code = c_bessel_i0(x, result)
    end if
    status = int(code)
  end subroutine rm_bessel_i0_f64

  subroutine rm_bessel_i0_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_i0_f32(x, result, detail)
    else
      code = c_bessel_i0_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_bessel_i0_f32

  subroutine rm_bessel_i1_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_i1(x, result, detail)
    else
      code = c_bessel_i1(x, result)
    end if
    status = int(code)
  end subroutine rm_bessel_i1_f64

  subroutine rm_bessel_i1_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_i1_f32(x, result, detail)
    else
      code = c_bessel_i1_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_bessel_i1_f32

  subroutine rm_bessel_i0e_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_i0e(x, result, detail)
    else
      code = c_bessel_i0e(x, result)
    end if
    status = int(code)
  end subroutine rm_bessel_i0e_f64

  subroutine rm_bessel_i0e_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_i0e_f32(x, result, detail)
    else
      code = c_bessel_i0e_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_bessel_i0e_f32

  subroutine rm_bessel_i1e_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_i1e(x, result, detail)
    else
      code = c_bessel_i1e(x, result)
    end if
    status = int(code)
  end subroutine rm_bessel_i1e_f64

  subroutine rm_bessel_i1e_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_i1e_f32(x, result, detail)
    else
      code = c_bessel_i1e_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_bessel_i1e_f32

  subroutine rm_bessel_k0_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_k0(x, result, detail)
    else
      code = c_bessel_k0(x, result)
    end if
    status = int(code)
  end subroutine rm_bessel_k0_f64

  subroutine rm_bessel_k0_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_k0_f32(x, result, detail)
    else
      code = c_bessel_k0_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_bessel_k0_f32

  subroutine rm_bessel_k1_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_k1(x, result, detail)
    else
      code = c_bessel_k1(x, result)
    end if
    status = int(code)
  end subroutine rm_bessel_k1_f64

  subroutine rm_bessel_k1_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_k1_f32(x, result, detail)
    else
      code = c_bessel_k1_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_bessel_k1_f32

  subroutine rm_bessel_k0e_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_k0e(x, result, detail)
    else
      code = c_bessel_k0e(x, result)
    end if
    status = int(code)
  end subroutine rm_bessel_k0e_f64

  subroutine rm_bessel_k0e_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_k0e_f32(x, result, detail)
    else
      code = c_bessel_k0e_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_bessel_k0e_f32

  subroutine rm_bessel_k1e_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_k1e(x, result, detail)
    else
      code = c_bessel_k1e(x, result)
    end if
    status = int(code)
  end subroutine rm_bessel_k1e_f64

  subroutine rm_bessel_k1e_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_k1e_f32(x, result, detail)
    else
      code = c_bessel_k1e_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_bessel_k1e_f32

  subroutine rm_cosm1_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_cosm1(x, result, detail)
    else
      code = c_cosm1(x, result)
    end if
    status = int(code)
  end subroutine rm_cosm1_f64

  subroutine rm_cosm1_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_cosm1_f32(x, result, detail)
    else
      code = c_cosm1_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_cosm1_f32

  subroutine rm_expit_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_expit(x, result, detail)
    else
      code = c_expit(x, result)
    end if
    status = int(code)
  end subroutine rm_expit_f64

  subroutine rm_expit_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_expit_f32(x, result, detail)
    else
      code = c_expit_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_expit_f32

  subroutine rm_exprel_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_exprel(x, result, detail)
    else
      code = c_exprel(x, result)
    end if
    status = int(code)
  end subroutine rm_exprel_f64

  subroutine rm_exprel_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_exprel_f32(x, result, detail)
    else
      code = c_exprel_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_exprel_f32

  subroutine rm_log1mexp_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_log1mexp(x, result, detail)
    else
      code = c_log1mexp(x, result)
    end if
    status = int(code)
  end subroutine rm_log1mexp_f64

  subroutine rm_log1mexp_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_log1mexp_f32(x, result, detail)
    else
      code = c_log1mexp_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_log1mexp_f32

  subroutine rm_log1pexp_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_log1pexp(x, result, detail)
    else
      code = c_log1pexp(x, result)
    end if
    status = int(code)
  end subroutine rm_log1pexp_f64

  subroutine rm_log1pexp_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_log1pexp_f32(x, result, detail)
    else
      code = c_log1pexp_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_log1pexp_f32

  subroutine rm_log1pmx_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_log1pmx(x, result, detail)
    else
      code = c_log1pmx(x, result)
    end if
    status = int(code)
  end subroutine rm_log1pmx_f64

  subroutine rm_log1pmx_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_log1pmx_f32(x, result, detail)
    else
      code = c_log1pmx_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_log1pmx_f32

  subroutine rm_log_expit_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_log_expit(x, result, detail)
    else
      code = c_log_expit(x, result)
    end if
    status = int(code)
  end subroutine rm_log_expit_f64

  subroutine rm_log_expit_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_log_expit_f32(x, result, detail)
    else
      code = c_log_expit_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_log_expit_f32

  subroutine rm_logit_f64(p, result, status, detail)
    real(c_double), intent(in) :: p
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_logit(p, result, detail)
    else
      code = c_logit(p, result)
    end if
    status = int(code)
  end subroutine rm_logit_f64

  subroutine rm_logit_f32(p, result, status, detail)
    real(c_float), intent(in) :: p
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_logit_f32(p, result, detail)
    else
      code = c_logit_f32(p, result)
    end if
    status = int(code)
  end subroutine rm_logit_f32

  subroutine rm_logaddexp_f64(a, b, result, status, detail)
    real(c_double), intent(in) :: a
    real(c_double), intent(in) :: b
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_logaddexp(a, b, result, detail)
    else
      code = c_logaddexp(a, b, result)
    end if
    status = int(code)
  end subroutine rm_logaddexp_f64

  subroutine rm_logaddexp_f32(a, b, result, status, detail)
    real(c_float), intent(in) :: a
    real(c_float), intent(in) :: b
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_logaddexp_f32(a, b, result, detail)
    else
      code = c_logaddexp_f32(a, b, result)
    end if
    status = int(code)
  end subroutine rm_logaddexp_f32

  subroutine rm_hypot3_f64(x, y, z, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(in) :: y
    real(c_double), intent(in) :: z
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_hypot3(x, y, z, result, detail)
    else
      code = c_hypot3(x, y, z, result)
    end if
    status = int(code)
  end subroutine rm_hypot3_f64

  subroutine rm_hypot3_f32(x, y, z, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(in) :: y
    real(c_float), intent(in) :: z
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_hypot3_f32(x, y, z, result, detail)
    else
      code = c_hypot3_f32(x, y, z, result)
    end if
    status = int(code)
  end subroutine rm_hypot3_f32

  subroutine rm_airy_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result(4)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_airy(x, result, detail)
    else
      code = c_airy(x, result)
    end if
    status = int(code)
  end subroutine rm_airy_f64

  subroutine rm_airy_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result(4)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_airy_f32(x, result, detail)
    else
      code = c_airy_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_airy_f32

  subroutine rm_airy_scaled_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result(4)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_airy_scaled(x, result, detail)
    else
      code = c_airy_scaled(x, result)
    end if
    status = int(code)
  end subroutine rm_airy_scaled_f64

  subroutine rm_airy_scaled_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result(4)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_airy_scaled_f32(x, result, detail)
    else
      code = c_airy_scaled_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_airy_scaled_f32

  subroutine rm_bessel_j_fill_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result(:)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_j_fill(x, result, int(size(result), c_int64_t), detail)
    else
      code = c_bessel_j_fill(x, result, int(size(result), c_int64_t))
    end if
    status = int(code)
  end subroutine rm_bessel_j_fill_f64

  subroutine rm_bessel_j_fill_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result(:)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_j_fill_f32(x, result, int(size(result), c_int64_t), detail)
    else
      code = c_bessel_j_fill_f32(x, result, int(size(result), c_int64_t))
    end if
    status = int(code)
  end subroutine rm_bessel_j_fill_f32

  subroutine rm_bessel_y_fill_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result(:)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_y_fill(x, result, int(size(result), c_int64_t), detail)
    else
      code = c_bessel_y_fill(x, result, int(size(result), c_int64_t))
    end if
    status = int(code)
  end subroutine rm_bessel_y_fill_f64

  subroutine rm_bessel_y_fill_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result(:)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_y_fill_f32(x, result, int(size(result), c_int64_t), detail)
    else
      code = c_bessel_y_fill_f32(x, result, int(size(result), c_int64_t))
    end if
    status = int(code)
  end subroutine rm_bessel_y_fill_f32

  subroutine rm_bessel_i_fill_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result(:)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_i_fill(x, result, int(size(result), c_int64_t), detail)
    else
      code = c_bessel_i_fill(x, result, int(size(result), c_int64_t))
    end if
    status = int(code)
  end subroutine rm_bessel_i_fill_f64

  subroutine rm_bessel_i_fill_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result(:)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_i_fill_f32(x, result, int(size(result), c_int64_t), detail)
    else
      code = c_bessel_i_fill_f32(x, result, int(size(result), c_int64_t))
    end if
    status = int(code)
  end subroutine rm_bessel_i_fill_f32

  subroutine rm_bessel_ie_fill_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result(:)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_ie_fill(x, result, int(size(result), c_int64_t), detail)
    else
      code = c_bessel_ie_fill(x, result, int(size(result), c_int64_t))
    end if
    status = int(code)
  end subroutine rm_bessel_ie_fill_f64

  subroutine rm_bessel_ie_fill_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result(:)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_ie_fill_f32(x, result, int(size(result), c_int64_t), detail)
    else
      code = c_bessel_ie_fill_f32(x, result, int(size(result), c_int64_t))
    end if
    status = int(code)
  end subroutine rm_bessel_ie_fill_f32

  subroutine rm_bessel_k_fill_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result(:)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_k_fill(x, result, int(size(result), c_int64_t), detail)
    else
      code = c_bessel_k_fill(x, result, int(size(result), c_int64_t))
    end if
    status = int(code)
  end subroutine rm_bessel_k_fill_f64

  subroutine rm_bessel_k_fill_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result(:)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_k_fill_f32(x, result, int(size(result), c_int64_t), detail)
    else
      code = c_bessel_k_fill_f32(x, result, int(size(result), c_int64_t))
    end if
    status = int(code)
  end subroutine rm_bessel_k_fill_f32

  subroutine rm_bessel_ke_fill_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result(:)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_ke_fill(x, result, int(size(result), c_int64_t), detail)
    else
      code = c_bessel_ke_fill(x, result, int(size(result), c_int64_t))
    end if
    status = int(code)
  end subroutine rm_bessel_ke_fill_f64

  subroutine rm_bessel_ke_fill_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result(:)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_ke_fill_f32(x, result, int(size(result), c_int64_t), detail)
    else
      code = c_bessel_ke_fill_f32(x, result, int(size(result), c_int64_t))
    end if
    status = int(code)
  end subroutine rm_bessel_ke_fill_f32

  subroutine rm_airy_ai_zeros_f64(result, status, detail)
    real(c_double), intent(out) :: result(:)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_airy_ai_zeros(result, int(size(result), c_int64_t), detail)
    else
      code = c_airy_ai_zeros(result, int(size(result), c_int64_t))
    end if
    status = int(code)
  end subroutine rm_airy_ai_zeros_f64

  subroutine rm_airy_ai_zeros_f32(result, status, detail)
    real(c_float), intent(out) :: result(:)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_airy_ai_zeros_f32(result, int(size(result), c_int64_t), detail)
    else
      code = c_airy_ai_zeros_f32(result, int(size(result), c_int64_t))
    end if
    status = int(code)
  end subroutine rm_airy_ai_zeros_f32

  subroutine rm_airy_aip_zeros_f64(result, status, detail)
    real(c_double), intent(out) :: result(:)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_airy_aip_zeros(result, int(size(result), c_int64_t), detail)
    else
      code = c_airy_aip_zeros(result, int(size(result), c_int64_t))
    end if
    status = int(code)
  end subroutine rm_airy_aip_zeros_f64

  subroutine rm_airy_aip_zeros_f32(result, status, detail)
    real(c_float), intent(out) :: result(:)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_airy_aip_zeros_f32(result, int(size(result), c_int64_t), detail)
    else
      code = c_airy_aip_zeros_f32(result, int(size(result), c_int64_t))
    end if
    status = int(code)
  end subroutine rm_airy_aip_zeros_f32

  subroutine rm_airy_bi_zeros_f64(result, status, detail)
    real(c_double), intent(out) :: result(:)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_airy_bi_zeros(result, int(size(result), c_int64_t), detail)
    else
      code = c_airy_bi_zeros(result, int(size(result), c_int64_t))
    end if
    status = int(code)
  end subroutine rm_airy_bi_zeros_f64

  subroutine rm_airy_bi_zeros_f32(result, status, detail)
    real(c_float), intent(out) :: result(:)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_airy_bi_zeros_f32(result, int(size(result), c_int64_t), detail)
    else
      code = c_airy_bi_zeros_f32(result, int(size(result), c_int64_t))
    end if
    status = int(code)
  end subroutine rm_airy_bi_zeros_f32

  subroutine rm_airy_bip_zeros_f64(result, status, detail)
    real(c_double), intent(out) :: result(:)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_airy_bip_zeros(result, int(size(result), c_int64_t), detail)
    else
      code = c_airy_bip_zeros(result, int(size(result), c_int64_t))
    end if
    status = int(code)
  end subroutine rm_airy_bip_zeros_f64

  subroutine rm_airy_bip_zeros_f32(result, status, detail)
    real(c_float), intent(out) :: result(:)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_airy_bip_zeros_f32(result, int(size(result), c_int64_t), detail)
    else
      code = c_airy_bip_zeros_f32(result, int(size(result), c_int64_t))
    end if
    status = int(code)
  end subroutine rm_airy_bip_zeros_f32

  subroutine rm_sinc_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_sinc(x, result, detail)
    else
      code = c_sinc(x, result)
    end if
    status = int(code)
  end subroutine rm_sinc_f64

  subroutine rm_sinc_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_sinc_f32(x, result, detail)
    else
      code = c_sinc_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_sinc_f32

  subroutine rm_sinc_pi_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_sinc_pi(x, result, detail)
    else
      code = c_sinc_pi(x, result)
    end if
    status = int(code)
  end subroutine rm_sinc_pi_f64

  subroutine rm_sinc_pi_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_sinc_pi_f32(x, result, detail)
    else
      code = c_sinc_pi_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_sinc_pi_f32

  subroutine rm_sqrt1pm1_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_sqrt1pm1(x, result, detail)
    else
      code = c_sqrt1pm1(x, result)
    end if
    status = int(code)
  end subroutine rm_sqrt1pm1_f64

  subroutine rm_sqrt1pm1_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_sqrt1pm1_f32(x, result, detail)
    else
      code = c_sqrt1pm1_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_sqrt1pm1_f32

  subroutine rm_entr_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_entr(x, result, detail)
    else
      code = c_entr(x, result)
    end if
    status = int(code)
  end subroutine rm_entr_f64

  subroutine rm_entr_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_entr_f32(x, result, detail)
    else
      code = c_entr_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_entr_f32

  subroutine rm_logsubexp_f64(a, b, result, status, detail)
    real(c_double), intent(in) :: a
    real(c_double), intent(in) :: b
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_logsubexp(a, b, result, detail)
    else
      code = c_logsubexp(a, b, result)
    end if
    status = int(code)
  end subroutine rm_logsubexp_f64

  subroutine rm_logsubexp_f32(a, b, result, status, detail)
    real(c_float), intent(in) :: a
    real(c_float), intent(in) :: b
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_logsubexp_f32(a, b, result, detail)
    else
      code = c_logsubexp_f32(a, b, result)
    end if
    status = int(code)
  end subroutine rm_logsubexp_f32

  subroutine rm_xlogy_f64(x, y, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(in) :: y
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_xlogy(x, y, result, detail)
    else
      code = c_xlogy(x, y, result)
    end if
    status = int(code)
  end subroutine rm_xlogy_f64

  subroutine rm_xlogy_f32(x, y, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(in) :: y
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_xlogy_f32(x, y, result, detail)
    else
      code = c_xlogy_f32(x, y, result)
    end if
    status = int(code)
  end subroutine rm_xlogy_f32

  subroutine rm_xlog1py_f64(x, y, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(in) :: y
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_xlog1py(x, y, result, detail)
    else
      code = c_xlog1py(x, y, result)
    end if
    status = int(code)
  end subroutine rm_xlog1py_f64

  subroutine rm_xlog1py_f32(x, y, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(in) :: y
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_xlog1py_f32(x, y, result, detail)
    else
      code = c_xlog1py_f32(x, y, result)
    end if
    status = int(code)
  end subroutine rm_xlog1py_f32

  subroutine rm_rel_entr_f64(x, y, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(in) :: y
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_rel_entr(x, y, result, detail)
    else
      code = c_rel_entr(x, y, result)
    end if
    status = int(code)
  end subroutine rm_rel_entr_f64

  subroutine rm_rel_entr_f32(x, y, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(in) :: y
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_rel_entr_f32(x, y, result, detail)
    else
      code = c_rel_entr_f32(x, y, result)
    end if
    status = int(code)
  end subroutine rm_rel_entr_f32

  subroutine rm_powm1_f64(x, y, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(in) :: y
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_powm1(x, y, result, detail)
    else
      code = c_powm1(x, y, result)
    end if
    status = int(code)
  end subroutine rm_powm1_f64

  subroutine rm_powm1_f32(x, y, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(in) :: y
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_powm1_f32(x, y, result, detail)
    else
      code = c_powm1_f32(x, y, result)
    end if
    status = int(code)
  end subroutine rm_powm1_f32

  subroutine rm_spherical_bessel_j_f64(n, x, result, status, detail)
    integer(c_int32_t), intent(in) :: n
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (n < 0) then
      status = rm_invalid_input + 256 * 1
      return
    end if
    if (present(detail)) then
      code = c_spherical_bessel_j(n, x, result, detail)
    else
      code = c_spherical_bessel_j(n, x, result)
    end if
    status = int(code)
  end subroutine rm_spherical_bessel_j_f64

  subroutine rm_spherical_bessel_j_f32(n, x, result, status, detail)
    integer(c_int32_t), intent(in) :: n
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (n < 0) then
      status = rm_invalid_input + 256 * 1
      return
    end if
    if (present(detail)) then
      code = c_spherical_bessel_j_f32(n, x, result, detail)
    else
      code = c_spherical_bessel_j_f32(n, x, result)
    end if
    status = int(code)
  end subroutine rm_spherical_bessel_j_f32

  subroutine rm_spherical_bessel_y_f64(n, x, result, status, detail)
    integer(c_int32_t), intent(in) :: n
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (n < 0) then
      status = rm_invalid_input + 256 * 1
      return
    end if
    if (present(detail)) then
      code = c_spherical_bessel_y(n, x, result, detail)
    else
      code = c_spherical_bessel_y(n, x, result)
    end if
    status = int(code)
  end subroutine rm_spherical_bessel_y_f64

  subroutine rm_spherical_bessel_y_f32(n, x, result, status, detail)
    integer(c_int32_t), intent(in) :: n
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (n < 0) then
      status = rm_invalid_input + 256 * 1
      return
    end if
    if (present(detail)) then
      code = c_spherical_bessel_y_f32(n, x, result, detail)
    else
      code = c_spherical_bessel_y_f32(n, x, result)
    end if
    status = int(code)
  end subroutine rm_spherical_bessel_y_f32

  subroutine rm_logsumexp_f64(x, result, status, detail)
    real(c_double), intent(in) :: x(:)
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_logsumexp(x, int(size(x), c_int64_t), result, detail)
    else
      code = c_logsumexp(x, int(size(x), c_int64_t), result)
    end if
    status = int(code)
  end subroutine rm_logsumexp_f64

  subroutine rm_logsumexp_f32(x, result, status, detail)
    real(c_float), intent(in) :: x(:)
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_logsumexp_f32(x, int(size(x), c_int64_t), result, detail)
    else
      code = c_logsumexp_f32(x, int(size(x), c_int64_t), result)
    end if
    status = int(code)
  end subroutine rm_logsumexp_f32

  subroutine rm_logsumexp_weighted_f64(x, w, result, sign, status, detail)
    real(c_double), intent(in) :: x(:)
    real(c_double), intent(in) :: w(:)
    real(c_double), intent(out) :: result
    real(c_double), intent(out) :: sign
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    sign = 0
    if (size(w) /= size(x)) then
      status = rm_invalid_input + 256 * 2
      return
    end if
    if (present(detail)) then
      code = c_logsumexp_weighted(x, w, int(size(x), c_int64_t), result, sign, detail)
    else
      code = c_logsumexp_weighted(x, w, int(size(x), c_int64_t), result, sign)
    end if
    status = int(code)
  end subroutine rm_logsumexp_weighted_f64

  subroutine rm_logsumexp_weighted_f32(x, w, result, sign, status, detail)
    real(c_float), intent(in) :: x(:)
    real(c_float), intent(in) :: w(:)
    real(c_float), intent(out) :: result
    real(c_float), intent(out) :: sign
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    sign = 0
    if (size(w) /= size(x)) then
      status = rm_invalid_input + 256 * 2
      return
    end if
    if (present(detail)) then
      code = c_logsumexp_weighted_f32(x, w, int(size(x), c_int64_t), result, sign, detail)
    else
      code = c_logsumexp_weighted_f32(x, w, int(size(x), c_int64_t), result, sign)
    end if
    status = int(code)
  end subroutine rm_logsumexp_weighted_f32

  subroutine rm_binomial_u(n, k, result, status, correlation, detail)
    type(measured), intent(in) :: n, k
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 'n', 'k'], inp=[n, k], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_binomial)
  end subroutine rm_binomial_u

  subroutine rm_binomial_cdf_u(k, n, p, result, status, correlation, detail)
    real(c_double), intent(in) :: k
    real(c_double), intent(in) :: n
    type(measured), intent(in) :: p
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 'p'], inp=[p], res=result, &
               status=status, correlation=correlation, detail=detail, fkn=c_p_binomial_cdf, k_lead=k, n2_lead=n)
  end subroutine rm_binomial_cdf_u

  subroutine rm_log1pexp_u(x, result, status, correlation, detail)
    type(measured), intent(in) :: x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 'x'], inp=[x], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_log1pexp)
  end subroutine rm_log1pexp_u

  subroutine rm_logit_u(p, result, status, correlation, detail)
    type(measured), intent(in) :: p
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 'p'], inp=[p], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_logit)
  end subroutine rm_logit_u

  subroutine rm_expit_u(x, result, status, correlation, detail)
    type(measured), intent(in) :: x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 'x'], inp=[x], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_expit)
  end subroutine rm_expit_u

  subroutine rm_sinc_u(x, result, status, correlation, detail)
    type(measured), intent(in) :: x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 'x'], inp=[x], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_sinc)
  end subroutine rm_sinc_u

  subroutine rm_exprel_u(x, result, status, correlation, detail)
    type(measured), intent(in) :: x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 'x'], inp=[x], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_exprel)
  end subroutine rm_exprel_u

  subroutine rm_xlogy_u(x, y, result, status, correlation, detail)
    type(measured), intent(in) :: x, y
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 'x', 'y'], inp=[x, y], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_xlogy)
  end subroutine rm_xlogy_u

  subroutine rm_dilog_u(x, result, status, correlation, detail)
    type(measured), intent(in) :: x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 'x'], inp=[x], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_dilog)
  end subroutine rm_dilog_u

  subroutine rm_dirichlet_eta_u(s, result, status, correlation, detail)
    type(measured), intent(in) :: s
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 's'], inp=[s], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_dirichlet_eta)
  end subroutine rm_dirichlet_eta_u

  subroutine rm_erfc_inv_u(q, result, status, correlation, detail)
    type(measured), intent(in) :: q
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 'q'], inp=[q], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_erfc_inv)
  end subroutine rm_erfc_inv_u

  subroutine rm_expint_en_u(n, x, result, status, correlation, detail)
    integer(c_int32_t), intent(in) :: n
    type(measured), intent(in) :: x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    result%n_inputs = 1
    if (n < 0) then
      status = rm_invalid_input + 256 * 1
      return
    end if
    call run_u(names=[character(len=8) :: 'x'], inp=[x], res=result, &
               status=status, correlation=correlation, detail=detail, fn=c_p_expint_en, n_lead=n)
  end subroutine rm_expint_en_u

  subroutine rm_f_cdf_u(d1, d2, x, result, status, correlation, detail)
    type(measured), intent(in) :: d1, d2, x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 'd1', 'd2', 'x'], inp=[d1, d2, x], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_f_cdf)
  end subroutine rm_f_cdf_u

  subroutine rm_f_sf_u(d1, d2, x, result, status, correlation, detail)
    type(measured), intent(in) :: d1, d2, x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 'd1', 'd2', 'x'], inp=[d1, d2, x], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_f_sf)
  end subroutine rm_f_sf_u

  subroutine rm_hurwitz_zeta_u(s, q, result, status, correlation, detail)
    type(measured), intent(in) :: s, q
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 's', 'q'], inp=[s, q], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_hurwitz_zeta)
  end subroutine rm_hurwitz_zeta_u

  subroutine rm_ln_binomial_u(n, k, result, status, correlation, detail)
    type(measured), intent(in) :: n, k
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 'n', 'k'], inp=[n, k], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_ln_binomial)
  end subroutine rm_ln_binomial_u

  subroutine rm_ln_erfc_u(x, result, status, correlation, detail)
    type(measured), intent(in) :: x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 'x'], inp=[x], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_ln_erfc)
  end subroutine rm_ln_erfc_u

  subroutine rm_ln_normal_cdf_u(x, result, status, correlation, detail)
    type(measured), intent(in) :: x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 'x'], inp=[x], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_ln_normal_cdf)
  end subroutine rm_ln_normal_cdf_u

  subroutine rm_ln_normal_quantile_u(ln_p, result, status, correlation, detail)
    type(measured), intent(in) :: ln_p
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 'ln_p'], inp=[ln_p], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_ln_normal_quantile)
  end subroutine rm_ln_normal_quantile_u

  subroutine rm_ln_pochhammer_u(x, n, result, status, correlation, detail)
    type(measured), intent(in) :: x, n
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 'x', 'n'], inp=[x, n], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_ln_pochhammer)
  end subroutine rm_ln_pochhammer_u

  subroutine rm_normal_cdf_u(x, result, status, correlation, detail)
    type(measured), intent(in) :: x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 'x'], inp=[x], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_normal_cdf)
  end subroutine rm_normal_cdf_u

  subroutine rm_normal_quantile_u(p, result, status, correlation, detail)
    type(measured), intent(in) :: p
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 'p'], inp=[p], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_normal_quantile)
  end subroutine rm_normal_quantile_u

  subroutine rm_normal_quantile_upper_u(q, result, status, correlation, detail)
    type(measured), intent(in) :: q
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 'q'], inp=[q], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_normal_quantile_upper)
  end subroutine rm_normal_quantile_upper_u

  subroutine rm_polygamma_u(n, x, result, status, correlation, detail)
    integer(c_int32_t), intent(in) :: n
    type(measured), intent(in) :: x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    result%n_inputs = 1
    if (n < 0) then
      status = rm_invalid_input + 256 * 1
      return
    end if
    call run_u(names=[character(len=8) :: 'x'], inp=[x], res=result, &
               status=status, correlation=correlation, detail=detail, fn=c_p_polygamma, n_lead=n)
  end subroutine rm_polygamma_u

  subroutine rm_struve_h0_u(x, result, status, correlation, detail)
    type(measured), intent(in) :: x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 'x'], inp=[x], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_struve_h0)
  end subroutine rm_struve_h0_u

  subroutine rm_struve_h1_u(x, result, status, correlation, detail)
    type(measured), intent(in) :: x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 'x'], inp=[x], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_struve_h1)
  end subroutine rm_struve_h1_u

  subroutine rm_struve_l0_u(x, result, status, correlation, detail)
    type(measured), intent(in) :: x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 'x'], inp=[x], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_struve_l0)
  end subroutine rm_struve_l0_u

  subroutine rm_struve_l1_u(x, result, status, correlation, detail)
    type(measured), intent(in) :: x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 'x'], inp=[x], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_struve_l1)
  end subroutine rm_struve_l1_u

  subroutine rm_student_t_cdf_u(df, t, result, status, correlation, detail)
    type(measured), intent(in) :: df, t
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 'df', 't'], inp=[df, t], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_student_t_cdf)
  end subroutine rm_student_t_cdf_u

  subroutine rm_zetac_u(s, result, status, correlation, detail)
    type(measured), intent(in) :: s
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 's'], inp=[s], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_zetac)
  end subroutine rm_zetac_u

  subroutine rm_beta_inc_c_u(a, b, x, result, status, correlation, detail)
    type(measured), intent(in) :: a, b, x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 'a', 'b', 'x'], inp=[a, b, x], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_beta_inc_c)
  end subroutine rm_beta_inc_c_u

  subroutine rm_erfi_u(x, result, status, correlation, detail)
    type(measured), intent(in) :: x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 'x'], inp=[x], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_erfi)
  end subroutine rm_erfi_u

  subroutine rm_erf_inv_u(p, result, status, correlation, detail)
    type(measured), intent(in) :: p
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 'p'], inp=[p], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_erf_inv)
  end subroutine rm_erf_inv_u

  subroutine rm_expint_e1_u(x, result, status, correlation, detail)
    type(measured), intent(in) :: x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 'x'], inp=[x], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_expint_e1)
  end subroutine rm_expint_e1_u

  subroutine rm_zeta_u(s, result, status, correlation, detail)
    type(measured), intent(in) :: s
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 's'], inp=[s], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_zeta)
  end subroutine rm_zeta_u

  subroutine rm_cos_integral_u(x, result, status, correlation, detail)
    type(measured), intent(in) :: x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 'x'], inp=[x], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_cos_integral)
  end subroutine rm_cos_integral_u

  subroutine rm_cosh_integral_u(x, result, status, correlation, detail)
    type(measured), intent(in) :: x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 'x'], inp=[x], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_cosh_integral)
  end subroutine rm_cosh_integral_u

  subroutine rm_expint_ei_u(x, result, status, correlation, detail)
    type(measured), intent(in) :: x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 'x'], inp=[x], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_expint_ei)
  end subroutine rm_expint_ei_u

  subroutine rm_expint_ei_scaled_u(x, result, status, correlation, detail)
    type(measured), intent(in) :: x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 'x'], inp=[x], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_expint_ei_scaled)
  end subroutine rm_expint_ei_scaled_u

  subroutine rm_expint_ein_u(x, result, status, correlation, detail)
    type(measured), intent(in) :: x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 'x'], inp=[x], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_expint_ein)
  end subroutine rm_expint_ein_u

  subroutine rm_fermi_dirac_u(s, x, result, status, correlation, detail)
    type(measured), intent(in) :: s, x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 's', 'x'], inp=[s, x], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_fermi_dirac)
  end subroutine rm_fermi_dirac_u

  subroutine rm_bose_einstein_u(s, x, result, status, correlation, detail)
    type(measured), intent(in) :: s, x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 's', 'x'], inp=[s, x], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_bose_einstein)
  end subroutine rm_bose_einstein_u

  subroutine rm_bessel_in_f64(n, x, result, status, detail)
    integer(c_int32_t), intent(in) :: n
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_in(n, x, result, detail)
    else
      code = c_bessel_in(n, x, result)
    end if
    status = int(code)
  end subroutine rm_bessel_in_f64

  subroutine rm_bessel_in_f32(n, x, result, status, detail)
    integer(c_int32_t), intent(in) :: n
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_in_f32(n, x, result, detail)
    else
      code = c_bessel_in_f32(n, x, result)
    end if
    status = int(code)
  end subroutine rm_bessel_in_f32

  subroutine rm_bessel_ine_f64(n, x, result, status, detail)
    integer(c_int32_t), intent(in) :: n
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_ine(n, x, result, detail)
    else
      code = c_bessel_ine(n, x, result)
    end if
    status = int(code)
  end subroutine rm_bessel_ine_f64

  subroutine rm_bessel_ine_f32(n, x, result, status, detail)
    integer(c_int32_t), intent(in) :: n
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_ine_f32(n, x, result, detail)
    else
      code = c_bessel_ine_f32(n, x, result)
    end if
    status = int(code)
  end subroutine rm_bessel_ine_f32

  subroutine rm_bessel_jn_f64(n, x, result, status, detail)
    integer(c_int32_t), intent(in) :: n
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_jn(n, x, result, detail)
    else
      code = c_bessel_jn(n, x, result)
    end if
    status = int(code)
  end subroutine rm_bessel_jn_f64

  subroutine rm_bessel_jn_f32(n, x, result, status, detail)
    integer(c_int32_t), intent(in) :: n
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_jn_f32(n, x, result, detail)
    else
      code = c_bessel_jn_f32(n, x, result)
    end if
    status = int(code)
  end subroutine rm_bessel_jn_f32

  subroutine rm_bessel_kn_f64(n, x, result, status, detail)
    integer(c_int32_t), intent(in) :: n
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_kn(n, x, result, detail)
    else
      code = c_bessel_kn(n, x, result)
    end if
    status = int(code)
  end subroutine rm_bessel_kn_f64

  subroutine rm_bessel_kn_f32(n, x, result, status, detail)
    integer(c_int32_t), intent(in) :: n
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_kn_f32(n, x, result, detail)
    else
      code = c_bessel_kn_f32(n, x, result)
    end if
    status = int(code)
  end subroutine rm_bessel_kn_f32

  subroutine rm_bessel_kne_f64(n, x, result, status, detail)
    integer(c_int32_t), intent(in) :: n
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_kne(n, x, result, detail)
    else
      code = c_bessel_kne(n, x, result)
    end if
    status = int(code)
  end subroutine rm_bessel_kne_f64

  subroutine rm_bessel_kne_f32(n, x, result, status, detail)
    integer(c_int32_t), intent(in) :: n
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_kne_f32(n, x, result, detail)
    else
      code = c_bessel_kne_f32(n, x, result)
    end if
    status = int(code)
  end subroutine rm_bessel_kne_f32

  subroutine rm_bessel_yn_f64(n, x, result, status, detail)
    integer(c_int32_t), intent(in) :: n
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_yn(n, x, result, detail)
    else
      code = c_bessel_yn(n, x, result)
    end if
    status = int(code)
  end subroutine rm_bessel_yn_f64

  subroutine rm_bessel_yn_f32(n, x, result, status, detail)
    integer(c_int32_t), intent(in) :: n
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bessel_yn_f32(n, x, result, detail)
    else
      code = c_bessel_yn_f32(n, x, result)
    end if
    status = int(code)
  end subroutine rm_bessel_yn_f32

  subroutine rm_cos_integral_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_cos_integral(x, result, detail)
    else
      code = c_cos_integral(x, result)
    end if
    status = int(code)
  end subroutine rm_cos_integral_f64

  subroutine rm_cos_integral_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_cos_integral_f32(x, result, detail)
    else
      code = c_cos_integral_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_cos_integral_f32

  subroutine rm_cos_integral_cin_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_cos_integral_cin(x, result, detail)
    else
      code = c_cos_integral_cin(x, result)
    end if
    status = int(code)
  end subroutine rm_cos_integral_cin_f64

  subroutine rm_cos_integral_cin_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_cos_integral_cin_f32(x, result, detail)
    else
      code = c_cos_integral_cin_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_cos_integral_cin_f32

  subroutine rm_cosh_integral_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_cosh_integral(x, result, detail)
    else
      code = c_cosh_integral(x, result)
    end if
    status = int(code)
  end subroutine rm_cosh_integral_f64

  subroutine rm_cosh_integral_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_cosh_integral_f32(x, result, detail)
    else
      code = c_cosh_integral_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_cosh_integral_f32

  subroutine rm_expint_ei_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_expint_ei(x, result, detail)
    else
      code = c_expint_ei(x, result)
    end if
    status = int(code)
  end subroutine rm_expint_ei_f64

  subroutine rm_expint_ei_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_expint_ei_f32(x, result, detail)
    else
      code = c_expint_ei_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_expint_ei_f32

  subroutine rm_expint_ei_scaled_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_expint_ei_scaled(x, result, detail)
    else
      code = c_expint_ei_scaled(x, result)
    end if
    status = int(code)
  end subroutine rm_expint_ei_scaled_f64

  subroutine rm_expint_ei_scaled_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_expint_ei_scaled_f32(x, result, detail)
    else
      code = c_expint_ei_scaled_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_expint_ei_scaled_f32

  subroutine rm_expint_ein_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_expint_ein(x, result, detail)
    else
      code = c_expint_ein(x, result)
    end if
    status = int(code)
  end subroutine rm_expint_ein_f64

  subroutine rm_expint_ein_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_expint_ein_f32(x, result, detail)
    else
      code = c_expint_ein_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_expint_ein_f32

  subroutine rm_fermi_dirac_f64(s, x, result, status, detail)
    real(c_double), intent(in) :: s
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_fermi_dirac(s, x, result, detail)
    else
      code = c_fermi_dirac(s, x, result)
    end if
    status = int(code)
  end subroutine rm_fermi_dirac_f64

  subroutine rm_fermi_dirac_f32(s, x, result, status, detail)
    real(c_float), intent(in) :: s
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_fermi_dirac_f32(s, x, result, detail)
    else
      code = c_fermi_dirac_f32(s, x, result)
    end if
    status = int(code)
  end subroutine rm_fermi_dirac_f32

  subroutine rm_bose_einstein_f64(s, x, result, status, detail)
    real(c_double), intent(in) :: s
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bose_einstein(s, x, result, detail)
    else
      code = c_bose_einstein(s, x, result)
    end if
    status = int(code)
  end subroutine rm_bose_einstein_f64

  subroutine rm_bose_einstein_f32(s, x, result, status, detail)
    real(c_float), intent(in) :: s
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_bose_einstein_f32(s, x, result, detail)
    else
      code = c_bose_einstein_f32(s, x, result)
    end if
    status = int(code)
  end subroutine rm_bose_einstein_f32

  subroutine rm_erf_complex_f64(re, im, result, status, detail)
    real(c_double), intent(in) :: re
    real(c_double), intent(in) :: im
    real(c_double), intent(out) :: result(2)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_erf_complex(re, im, result, detail)
    else
      code = c_erf_complex(re, im, result)
    end if
    status = int(code)
  end subroutine rm_erf_complex_f64

  subroutine rm_erf_complex_f32(re, im, result, status, detail)
    real(c_float), intent(in) :: re
    real(c_float), intent(in) :: im
    real(c_float), intent(out) :: result(2)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_erf_complex_f32(re, im, result, detail)
    else
      code = c_erf_complex_f32(re, im, result)
    end if
    status = int(code)
  end subroutine rm_erf_complex_f32

  subroutine rm_erfc_complex_f64(re, im, result, status, detail)
    real(c_double), intent(in) :: re
    real(c_double), intent(in) :: im
    real(c_double), intent(out) :: result(2)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_erfc_complex(re, im, result, detail)
    else
      code = c_erfc_complex(re, im, result)
    end if
    status = int(code)
  end subroutine rm_erfc_complex_f64

  subroutine rm_erfc_complex_f32(re, im, result, status, detail)
    real(c_float), intent(in) :: re
    real(c_float), intent(in) :: im
    real(c_float), intent(out) :: result(2)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_erfc_complex_f32(re, im, result, detail)
    else
      code = c_erfc_complex_f32(re, im, result)
    end if
    status = int(code)
  end subroutine rm_erfc_complex_f32

  subroutine rm_erfi_complex_f64(re, im, result, status, detail)
    real(c_double), intent(in) :: re
    real(c_double), intent(in) :: im
    real(c_double), intent(out) :: result(2)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_erfi_complex(re, im, result, detail)
    else
      code = c_erfi_complex(re, im, result)
    end if
    status = int(code)
  end subroutine rm_erfi_complex_f64

  subroutine rm_erfi_complex_f32(re, im, result, status, detail)
    real(c_float), intent(in) :: re
    real(c_float), intent(in) :: im
    real(c_float), intent(out) :: result(2)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_erfi_complex_f32(re, im, result, detail)
    else
      code = c_erfi_complex_f32(re, im, result)
    end if
    status = int(code)
  end subroutine rm_erfi_complex_f32

  subroutine rm_faddeeva_w_f64(re, im, result, status, detail)
    real(c_double), intent(in) :: re
    real(c_double), intent(in) :: im
    real(c_double), intent(out) :: result(2)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_faddeeva_w(re, im, result, detail)
    else
      code = c_faddeeva_w(re, im, result)
    end if
    status = int(code)
  end subroutine rm_faddeeva_w_f64

  subroutine rm_faddeeva_w_f32(re, im, result, status, detail)
    real(c_float), intent(in) :: re
    real(c_float), intent(in) :: im
    real(c_float), intent(out) :: result(2)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_faddeeva_w_f32(re, im, result, detail)
    else
      code = c_faddeeva_w_f32(re, im, result)
    end if
    status = int(code)
  end subroutine rm_faddeeva_w_f32

  subroutine rm_dirichlet_l_f64(re, im, q, n, result, status, detail)
    real(c_double), intent(in) :: re
    real(c_double), intent(in) :: im
    integer(c_int32_t), intent(in) :: q
    integer(c_int32_t), intent(in) :: n
    real(c_double), intent(out) :: result(2)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_dirichlet_l(re, im, q, n, result, detail)
    else
      code = c_dirichlet_l(re, im, q, n, result)
    end if
    status = int(code)
  end subroutine rm_dirichlet_l_f64

  subroutine rm_dirichlet_l_f32(re, im, q, n, result, status, detail)
    real(c_float), intent(in) :: re
    real(c_float), intent(in) :: im
    integer(c_int32_t), intent(in) :: q
    integer(c_int32_t), intent(in) :: n
    real(c_float), intent(out) :: result(2)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_dirichlet_l_f32(re, im, q, n, result, detail)
    else
      code = c_dirichlet_l_f32(re, im, q, n, result)
    end if
    status = int(code)
  end subroutine rm_dirichlet_l_f32

  subroutine rm_dirichlet_character_value_f64(q, n, m, result, status, detail)
    integer(c_int32_t), intent(in) :: q
    integer(c_int32_t), intent(in) :: n
    integer(c_int32_t), intent(in) :: m
    real(c_double), intent(out) :: result(2)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_dirichlet_character_value(q, n, m, result, detail)
    else
      code = c_dirichlet_character_value(q, n, m, result)
    end if
    status = int(code)
  end subroutine rm_dirichlet_character_value_f64

  subroutine rm_dirichlet_character_value_f32(q, n, m, result, status, detail)
    integer(c_int32_t), intent(in) :: q
    integer(c_int32_t), intent(in) :: n
    integer(c_int32_t), intent(in) :: m
    real(c_float), intent(out) :: result(2)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_dirichlet_character_value_f32(q, n, m, result, detail)
    else
      code = c_dirichlet_character_value_f32(q, n, m, result)
    end if
    status = int(code)
  end subroutine rm_dirichlet_character_value_f32

  subroutine rm_dirichlet_character_info_f64(q, n, result, status, detail)
    integer(c_int32_t), intent(in) :: q
    integer(c_int32_t), intent(in) :: n
    integer(c_int32_t), intent(out) :: result(4)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_dirichlet_character_info(q, n, result, detail)
    else
      code = c_dirichlet_character_info(q, n, result)
    end if
    status = int(code)
  end subroutine rm_dirichlet_character_info_f64

  subroutine rm_fermi_dirac_minus_half_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_fermi_dirac_minus_half(x, result, detail)
    else
      code = c_fermi_dirac_minus_half(x, result)
    end if
    status = int(code)
  end subroutine rm_fermi_dirac_minus_half_f64

  subroutine rm_fermi_dirac_minus_half_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_fermi_dirac_minus_half_f32(x, result, detail)
    else
      code = c_fermi_dirac_minus_half_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_fermi_dirac_minus_half_f32

  subroutine rm_fermi_dirac_half_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_fermi_dirac_half(x, result, detail)
    else
      code = c_fermi_dirac_half(x, result)
    end if
    status = int(code)
  end subroutine rm_fermi_dirac_half_f64

  subroutine rm_fermi_dirac_half_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_fermi_dirac_half_f32(x, result, detail)
    else
      code = c_fermi_dirac_half_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_fermi_dirac_half_f32

  subroutine rm_fermi_dirac_three_halves_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_fermi_dirac_three_halves(x, result, detail)
    else
      code = c_fermi_dirac_three_halves(x, result)
    end if
    status = int(code)
  end subroutine rm_fermi_dirac_three_halves_f64

  subroutine rm_fermi_dirac_three_halves_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_fermi_dirac_three_halves_f32(x, result, detail)
    else
      code = c_fermi_dirac_three_halves_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_fermi_dirac_three_halves_f32

  subroutine rm_fresnel_c_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_fresnel_c(x, result, detail)
    else
      code = c_fresnel_c(x, result)
    end if
    status = int(code)
  end subroutine rm_fresnel_c_f64

  subroutine rm_fresnel_c_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_fresnel_c_f32(x, result, detail)
    else
      code = c_fresnel_c_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_fresnel_c_f32

  subroutine rm_fresnel_s_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_fresnel_s(x, result, detail)
    else
      code = c_fresnel_s(x, result)
    end if
    status = int(code)
  end subroutine rm_fresnel_s_f64

  subroutine rm_fresnel_s_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_fresnel_s_f32(x, result, detail)
    else
      code = c_fresnel_s_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_fresnel_s_f32

  subroutine rm_fresnel_f_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_fresnel_f(x, result, detail)
    else
      code = c_fresnel_f(x, result)
    end if
    status = int(code)
  end subroutine rm_fresnel_f_f64

  subroutine rm_fresnel_f_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_fresnel_f_f32(x, result, detail)
    else
      code = c_fresnel_f_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_fresnel_f_f32

  subroutine rm_fresnel_g_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_fresnel_g(x, result, detail)
    else
      code = c_fresnel_g(x, result)
    end if
    status = int(code)
  end subroutine rm_fresnel_g_f64

  subroutine rm_fresnel_g_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_fresnel_g_f32(x, result, detail)
    else
      code = c_fresnel_g_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_fresnel_g_f32

  subroutine rm_hardy_z_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_hardy_z(x, result, detail)
    else
      code = c_hardy_z(x, result)
    end if
    status = int(code)
  end subroutine rm_hardy_z_f64

  subroutine rm_hardy_z_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_hardy_z_f32(x, result, detail)
    else
      code = c_hardy_z_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_hardy_z_f32

  subroutine rm_lambert_w0_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_lambert_w0(x, result, detail)
    else
      code = c_lambert_w0(x, result)
    end if
    status = int(code)
  end subroutine rm_lambert_w0_f64

  subroutine rm_lambert_w0_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_lambert_w0_f32(x, result, detail)
    else
      code = c_lambert_w0_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_lambert_w0_f32

  subroutine rm_lambert_wm1_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_lambert_wm1(x, result, detail)
    else
      code = c_lambert_wm1(x, result)
    end if
    status = int(code)
  end subroutine rm_lambert_wm1_f64

  subroutine rm_lambert_wm1_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_lambert_wm1_f32(x, result, detail)
    else
      code = c_lambert_wm1_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_lambert_wm1_f32

  subroutine rm_lambert_w0_prime_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_lambert_w0_prime(x, result, detail)
    else
      code = c_lambert_w0_prime(x, result)
    end if
    status = int(code)
  end subroutine rm_lambert_w0_prime_f64

  subroutine rm_lambert_w0_prime_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_lambert_w0_prime_f32(x, result, detail)
    else
      code = c_lambert_w0_prime_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_lambert_w0_prime_f32

  subroutine rm_lambert_wm1_prime_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_lambert_wm1_prime(x, result, detail)
    else
      code = c_lambert_wm1_prime(x, result)
    end if
    status = int(code)
  end subroutine rm_lambert_wm1_prime_f64

  subroutine rm_lambert_wm1_prime_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_lambert_wm1_prime_f32(x, result, detail)
    else
      code = c_lambert_wm1_prime_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_lambert_wm1_prime_f32

  subroutine rm_lambert_w0_branch_f64(p, result, status, detail)
    real(c_double), intent(in) :: p
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_lambert_w0_branch(p, result, detail)
    else
      code = c_lambert_w0_branch(p, result)
    end if
    status = int(code)
  end subroutine rm_lambert_w0_branch_f64

  subroutine rm_lambert_w0_branch_f32(p, result, status, detail)
    real(c_float), intent(in) :: p
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_lambert_w0_branch_f32(p, result, detail)
    else
      code = c_lambert_w0_branch_f32(p, result)
    end if
    status = int(code)
  end subroutine rm_lambert_w0_branch_f32

  subroutine rm_lambert_wm1_branch_f64(p, result, status, detail)
    real(c_double), intent(in) :: p
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_lambert_wm1_branch(p, result, detail)
    else
      code = c_lambert_wm1_branch(p, result)
    end if
    status = int(code)
  end subroutine rm_lambert_wm1_branch_f64

  subroutine rm_lambert_wm1_branch_f32(p, result, status, detail)
    real(c_float), intent(in) :: p
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_lambert_wm1_branch_f32(p, result, detail)
    else
      code = c_lambert_wm1_branch_f32(p, result)
    end if
    status = int(code)
  end subroutine rm_lambert_wm1_branch_f32

  subroutine rm_lambert_w0_prime_branch_f64(p, result, status, detail)
    real(c_double), intent(in) :: p
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_lambert_w0_prime_branch(p, result, detail)
    else
      code = c_lambert_w0_prime_branch(p, result)
    end if
    status = int(code)
  end subroutine rm_lambert_w0_prime_branch_f64

  subroutine rm_lambert_w0_prime_branch_f32(p, result, status, detail)
    real(c_float), intent(in) :: p
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_lambert_w0_prime_branch_f32(p, result, detail)
    else
      code = c_lambert_w0_prime_branch_f32(p, result)
    end if
    status = int(code)
  end subroutine rm_lambert_w0_prime_branch_f32

  subroutine rm_lambert_wm1_prime_branch_f64(p, result, status, detail)
    real(c_double), intent(in) :: p
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_lambert_wm1_prime_branch(p, result, detail)
    else
      code = c_lambert_wm1_prime_branch(p, result)
    end if
    status = int(code)
  end subroutine rm_lambert_wm1_prime_branch_f64

  subroutine rm_lambert_wm1_prime_branch_f32(p, result, status, detail)
    real(c_float), intent(in) :: p
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_lambert_wm1_prime_branch_f32(p, result, detail)
    else
      code = c_lambert_wm1_prime_branch_f32(p, result)
    end if
    status = int(code)
  end subroutine rm_lambert_wm1_prime_branch_f32

  subroutine rm_hyp1f1_f64(a, b, x, result, status, detail)
    real(c_double), intent(in) :: a
    real(c_double), intent(in) :: b
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_hyp1f1(a, b, x, result, detail)
    else
      code = c_hyp1f1(a, b, x, result)
    end if
    status = int(code)
  end subroutine rm_hyp1f1_f64

  subroutine rm_hyp1f1_f32(a, b, x, result, status, detail)
    real(c_float), intent(in) :: a
    real(c_float), intent(in) :: b
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_hyp1f1_f32(a, b, x, result, detail)
    else
      code = c_hyp1f1_f32(a, b, x, result)
    end if
    status = int(code)
  end subroutine rm_hyp1f1_f32

  subroutine rm_hyp1f1_regularized_f64(a, b, x, result, status, detail)
    real(c_double), intent(in) :: a
    real(c_double), intent(in) :: b
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_hyp1f1_regularized(a, b, x, result, detail)
    else
      code = c_hyp1f1_regularized(a, b, x, result)
    end if
    status = int(code)
  end subroutine rm_hyp1f1_regularized_f64

  subroutine rm_hyp1f1_regularized_f32(a, b, x, result, status, detail)
    real(c_float), intent(in) :: a
    real(c_float), intent(in) :: b
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_hyp1f1_regularized_f32(a, b, x, result, detail)
    else
      code = c_hyp1f1_regularized_f32(a, b, x, result)
    end if
    status = int(code)
  end subroutine rm_hyp1f1_regularized_f32

  subroutine rm_hyperu_f64(a, b, x, result, status, detail)
    real(c_double), intent(in) :: a
    real(c_double), intent(in) :: b
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_hyperu(a, b, x, result, detail)
    else
      code = c_hyperu(a, b, x, result)
    end if
    status = int(code)
  end subroutine rm_hyperu_f64

  subroutine rm_hyperu_f32(a, b, x, result, status, detail)
    real(c_float), intent(in) :: a
    real(c_float), intent(in) :: b
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_hyperu_f32(a, b, x, result, detail)
    else
      code = c_hyperu_f32(a, b, x, result)
    end if
    status = int(code)
  end subroutine rm_hyperu_f32

  subroutine rm_hyp2f1_f64(a, b, c, x, result, status, detail)
    real(c_double), intent(in) :: a
    real(c_double), intent(in) :: b
    real(c_double), intent(in) :: c
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_hyp2f1(a, b, c, x, result, detail)
    else
      code = c_hyp2f1(a, b, c, x, result)
    end if
    status = int(code)
  end subroutine rm_hyp2f1_f64

  subroutine rm_hyp2f1_f32(a, b, c, x, result, status, detail)
    real(c_float), intent(in) :: a
    real(c_float), intent(in) :: b
    real(c_float), intent(in) :: c
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_hyp2f1_f32(a, b, c, x, result, detail)
    else
      code = c_hyp2f1_f32(a, b, c, x, result)
    end if
    status = int(code)
  end subroutine rm_hyp2f1_f32

  subroutine rm_hyp2f1_regularized_f64(a, b, c, x, result, status, detail)
    real(c_double), intent(in) :: a
    real(c_double), intent(in) :: b
    real(c_double), intent(in) :: c
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_hyp2f1_regularized(a, b, c, x, result, detail)
    else
      code = c_hyp2f1_regularized(a, b, c, x, result)
    end if
    status = int(code)
  end subroutine rm_hyp2f1_regularized_f64

  subroutine rm_hyp2f1_regularized_f32(a, b, c, x, result, status, detail)
    real(c_float), intent(in) :: a
    real(c_float), intent(in) :: b
    real(c_float), intent(in) :: c
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_hyp2f1_regularized_f32(a, b, c, x, result, detail)
    else
      code = c_hyp2f1_regularized_f32(a, b, c, x, result)
    end if
    status = int(code)
  end subroutine rm_hyp2f1_regularized_f32

  subroutine rm_fresnel_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result(2)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_fresnel(x, result(1), result(2), detail)
    else
      code = c_fresnel(x, result(1), result(2))
    end if
    status = int(code)
  end subroutine rm_fresnel_f64

  subroutine rm_fresnel_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result(2)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_fresnel_f32(x, result(1), result(2), detail)
    else
      code = c_fresnel_f32(x, result(1), result(2))
    end if
    status = int(code)
  end subroutine rm_fresnel_f32

  subroutine rm_hurwitz_zeta_complex_f64(re, im, a, result, status, detail)
    real(c_double), intent(in) :: re
    real(c_double), intent(in) :: im
    real(c_double), intent(in) :: a
    real(c_double), intent(out) :: result(2)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_hurwitz_zeta_complex(re, im, a, result, detail)
    else
      code = c_hurwitz_zeta_complex(re, im, a, result)
    end if
    status = int(code)
  end subroutine rm_hurwitz_zeta_complex_f64

  subroutine rm_hurwitz_zeta_complex_f32(re, im, a, result, status, detail)
    real(c_float), intent(in) :: re
    real(c_float), intent(in) :: im
    real(c_float), intent(in) :: a
    real(c_float), intent(out) :: result(2)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_hurwitz_zeta_complex_f32(re, im, a, result, detail)
    else
      code = c_hurwitz_zeta_complex_f32(re, im, a, result)
    end if
    status = int(code)
  end subroutine rm_hurwitz_zeta_complex_f32

  subroutine rm_gram_point_f64(n, result, status, detail)
    integer(c_int32_t), intent(in) :: n
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_gram_point(n, result, detail)
    else
      code = c_gram_point(n, result)
    end if
    status = int(code)
  end subroutine rm_gram_point_f64

  subroutine rm_gram_point_f32(n, result, status, detail)
    integer(c_int32_t), intent(in) :: n
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_gram_point_f32(n, result, detail)
    else
      code = c_gram_point_f32(n, result)
    end if
    status = int(code)
  end subroutine rm_gram_point_f32

  function rm_function_count() result(count)
    integer(c_int32_t) :: count
    count = c_function_count()
  end function rm_function_count

  subroutine rm_function_name(id, name, status)
    integer(c_int32_t), intent(in) :: id
    character(len=*), intent(out) :: name
    integer, intent(out) :: status
    character(kind=c_char) :: buffer(len(name) + 1)
    buffer = c_null_char
    name = ''
    status = int(c_function_name(id, buffer, size(buffer, kind=c_size_t)))
    if (status == 0) name = chars_to_string(buffer)
  end subroutine rm_function_name

  subroutine rm_fresnel_c_u(x, result, status, correlation, detail)
    type(measured), intent(in) :: x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 'x'], inp=[x], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_fresnel_c)
  end subroutine rm_fresnel_c_u

  subroutine rm_fresnel_s_u(x, result, status, correlation, detail)
    type(measured), intent(in) :: x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 'x'], inp=[x], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_fresnel_s)
  end subroutine rm_fresnel_s_u

  subroutine rm_hyp1f1_u(a, b, x, result, status, detail)
    type(measured), intent(in) :: a, b, x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    type(c_measured_out) :: out
    integer :: pos
    character(len=8), parameter :: names(*) = [character(len=8) :: 'a', 'b', 'x']
    status = int(c_u_hyp1f1( &
      c_measured(a%value, a%std_dev), c_measured(b%value, b%std_dev), c_measured(x%value, x%std_dev), out, detail))
    if (status /= 0) return
    result%value = out%value
    result%std_dev = out%std_dev
    result%note_kind = int(iand(out%note, 255_c_int32_t))
    pos = int(out%note/256_c_int32_t)
    if (pos >= 1 .and. pos <= size(names)) result%note_input = trim(names(pos))
  end subroutine rm_hyp1f1_u

  subroutine rm_hyperu_u(a, b, x, result, status, detail)
    type(measured), intent(in) :: a, b, x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    type(c_measured_out) :: out
    integer :: pos
    character(len=8), parameter :: names(*) = [character(len=8) :: 'a', 'b', 'x']
    status = int(c_u_hyperu( &
      c_measured(a%value, a%std_dev), c_measured(b%value, b%std_dev), c_measured(x%value, x%std_dev), out, detail))
    if (status /= 0) return
    result%value = out%value
    result%std_dev = out%std_dev
    result%note_kind = int(iand(out%note, 255_c_int32_t))
    pos = int(out%note/256_c_int32_t)
    if (pos >= 1 .and. pos <= size(names)) result%note_input = trim(names(pos))
  end subroutine rm_hyperu_u

  subroutine rm_lambert_w0_u(x, result, status, detail)
    type(measured), intent(in) :: x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    type(c_measured_out) :: out
    integer :: pos
    character(len=8), parameter :: names(*) = [character(len=8) :: 'x']
    status = int(c_u_lambert_w0( &
      c_measured(x%value, x%std_dev), out, detail))
    if (status /= 0) return
    result%value = out%value
    result%std_dev = out%std_dev
    result%note_kind = int(iand(out%note, 255_c_int32_t))
    pos = int(out%note/256_c_int32_t)
    if (pos >= 1 .and. pos <= size(names)) result%note_input = trim(names(pos))
  end subroutine rm_lambert_w0_u

  subroutine rm_lambert_wm1_u(x, result, status, detail)
    type(measured), intent(in) :: x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    type(c_measured_out) :: out
    integer :: pos
    character(len=8), parameter :: names(*) = [character(len=8) :: 'x']
    status = int(c_u_lambert_wm1( &
      c_measured(x%value, x%std_dev), out, detail))
    if (status /= 0) return
    result%value = out%value
    result%std_dev = out%std_dev
    result%note_kind = int(iand(out%note, 255_c_int32_t))
    pos = int(out%note/256_c_int32_t)
    if (pos >= 1 .and. pos <= size(names)) result%note_input = trim(names(pos))
  end subroutine rm_lambert_wm1_u

  subroutine rm_sin_cos_integral_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result(2)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_sin_cos_integral(x, result(1), result(2), detail)
    else
      code = c_sin_cos_integral(x, result(1), result(2))
    end if
    status = int(code)
  end subroutine rm_sin_cos_integral_f64

  subroutine rm_sin_cos_integral_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result(2)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_sin_cos_integral_f32(x, result(1), result(2), detail)
    else
      code = c_sin_cos_integral_f32(x, result(1), result(2))
    end if
    status = int(code)
  end subroutine rm_sin_cos_integral_f32

  subroutine rm_ln_hyp1f1_f64(a, b, x, result, status, detail)
    real(c_double), intent(in) :: a
    real(c_double), intent(in) :: b
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_ln_hyp1f1(a, b, x, result, detail)
    else
      code = c_ln_hyp1f1(a, b, x, result)
    end if
    status = int(code)
  end subroutine rm_ln_hyp1f1_f64

  subroutine rm_ln_hyp1f1_f32(a, b, x, result, status, detail)
    real(c_float), intent(in) :: a
    real(c_float), intent(in) :: b
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_ln_hyp1f1_f32(a, b, x, result, detail)
    else
      code = c_ln_hyp1f1_f32(a, b, x, result)
    end if
    status = int(code)
  end subroutine rm_ln_hyp1f1_f32

  subroutine rm_riemann_siegel_theta_f64(t, result, status, detail)
    real(c_double), intent(in) :: t
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_riemann_siegel_theta(t, result, detail)
    else
      code = c_riemann_siegel_theta(t, result)
    end if
    status = int(code)
  end subroutine rm_riemann_siegel_theta_f64

  subroutine rm_riemann_siegel_theta_f32(t, result, status, detail)
    real(c_float), intent(in) :: t
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_riemann_siegel_theta_f32(t, result, detail)
    else
      code = c_riemann_siegel_theta_f32(t, result)
    end if
    status = int(code)
  end subroutine rm_riemann_siegel_theta_f32

  subroutine rm_polylog_f64(s, x, result, status, detail)
    real(c_double), intent(in) :: s
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_polylog(s, x, result, detail)
    else
      code = c_polylog(s, x, result)
    end if
    status = int(code)
  end subroutine rm_polylog_f64

  subroutine rm_polylog_f32(s, x, result, status, detail)
    real(c_float), intent(in) :: s
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_polylog_f32(s, x, result, detail)
    else
      code = c_polylog_f32(s, x, result)
    end if
    status = int(code)
  end subroutine rm_polylog_f32

  subroutine rm_zeta_complex_f64(re, im, result, status, detail)
    real(c_double), intent(in) :: re
    real(c_double), intent(in) :: im
    real(c_double), intent(out) :: result(2)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_zeta_complex(re, im, result, detail)
    else
      code = c_zeta_complex(re, im, result)
    end if
    status = int(code)
  end subroutine rm_zeta_complex_f64

  subroutine rm_zeta_complex_f32(re, im, result, status, detail)
    real(c_float), intent(in) :: re
    real(c_float), intent(in) :: im
    real(c_float), intent(out) :: result(2)
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_zeta_complex_f32(re, im, result, detail)
    else
      code = c_zeta_complex_f32(re, im, result)
    end if
    status = int(code)
  end subroutine rm_zeta_complex_f32

  subroutine rm_zeta_zero_f64(n, result, status, detail)
    integer(c_int32_t), intent(in) :: n
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_zeta_zero(n, result, detail)
    else
      code = c_zeta_zero(n, result)
    end if
    status = int(code)
  end subroutine rm_zeta_zero_f64

  subroutine rm_zeta_zero_f32(n, result, status, detail)
    integer(c_int32_t), intent(in) :: n
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_zeta_zero_f32(n, result, detail)
    else
      code = c_zeta_zero_f32(n, result)
    end if
    status = int(code)
  end subroutine rm_zeta_zero_f32

  subroutine rm_stieltjes_gamma_f64(k, result, status, detail)
    integer(c_int32_t), intent(in) :: k
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_stieltjes_gamma(k, result, detail)
    else
      code = c_stieltjes_gamma(k, result)
    end if
    status = int(code)
  end subroutine rm_stieltjes_gamma_f64

  subroutine rm_stieltjes_gamma_f32(k, result, status, detail)
    integer(c_int32_t), intent(in) :: k
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_stieltjes_gamma_f32(k, result, detail)
    else
      code = c_stieltjes_gamma_f32(k, result)
    end if
    status = int(code)
  end subroutine rm_stieltjes_gamma_f32

  subroutine rm_log_integral_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_log_integral(x, result, detail)
    else
      code = c_log_integral(x, result)
    end if
    status = int(code)
  end subroutine rm_log_integral_f64

  subroutine rm_log_integral_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_log_integral_f32(x, result, detail)
    else
      code = c_log_integral_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_log_integral_f32

  subroutine rm_log_integral_offset_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_log_integral_offset(x, result, detail)
    else
      code = c_log_integral_offset(x, result)
    end if
    status = int(code)
  end subroutine rm_log_integral_offset_f64

  subroutine rm_log_integral_offset_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_log_integral_offset_f32(x, result, detail)
    else
      code = c_log_integral_offset_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_log_integral_offset_f32

  subroutine rm_sin_integral_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_sin_integral(x, result, detail)
    else
      code = c_sin_integral(x, result)
    end if
    status = int(code)
  end subroutine rm_sin_integral_f64

  subroutine rm_sin_integral_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_sin_integral_f32(x, result, detail)
    else
      code = c_sin_integral_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_sin_integral_f32

  subroutine rm_sin_integral_si_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_sin_integral_si(x, result, detail)
    else
      code = c_sin_integral_si(x, result)
    end if
    status = int(code)
  end subroutine rm_sin_integral_si_f64

  subroutine rm_sin_integral_si_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_sin_integral_si_f32(x, result, detail)
    else
      code = c_sin_integral_si_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_sin_integral_si_f32

  subroutine rm_sinh_integral_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_sinh_integral(x, result, detail)
    else
      code = c_sinh_integral(x, result)
    end if
    status = int(code)
  end subroutine rm_sinh_integral_f64

  subroutine rm_sinh_integral_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_sinh_integral_f32(x, result, detail)
    else
      code = c_sinh_integral_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_sinh_integral_f32

  subroutine rm_trig_integral_f_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_trig_integral_f(x, result, detail)
    else
      code = c_trig_integral_f(x, result)
    end if
    status = int(code)
  end subroutine rm_trig_integral_f_f64

  subroutine rm_trig_integral_f_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_trig_integral_f_f32(x, result, detail)
    else
      code = c_trig_integral_f_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_trig_integral_f_f32

  subroutine rm_trig_integral_g_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_trig_integral_g(x, result, detail)
    else
      code = c_trig_integral_g(x, result)
    end if
    status = int(code)
  end subroutine rm_trig_integral_g_f64

  subroutine rm_trig_integral_g_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_trig_integral_g_f32(x, result, detail)
    else
      code = c_trig_integral_g_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_trig_integral_g_f32

  subroutine rm_wright_omega_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_wright_omega(x, result, detail)
    else
      code = c_wright_omega(x, result)
    end if
    status = int(code)
  end subroutine rm_wright_omega_f64

  subroutine rm_wright_omega_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_wright_omega_f32(x, result, detail)
    else
      code = c_wright_omega_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_wright_omega_f32

  subroutine rm_wright_omega_prime_f64(x, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_wright_omega_prime(x, result, detail)
    else
      code = c_wright_omega_prime(x, result)
    end if
    status = int(code)
  end subroutine rm_wright_omega_prime_f64

  subroutine rm_wright_omega_prime_f32(x, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_wright_omega_prime_f32(x, result, detail)
    else
      code = c_wright_omega_prime_f32(x, result)
    end if
    status = int(code)
  end subroutine rm_wright_omega_prime_f32

  subroutine rm_voigt_profile_f64(x, sigma, gamma, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(in) :: sigma
    real(c_double), intent(in) :: gamma
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_voigt_profile(x, sigma, gamma, result, detail)
    else
      code = c_voigt_profile(x, sigma, gamma, result)
    end if
    status = int(code)
  end subroutine rm_voigt_profile_f64

  subroutine rm_voigt_profile_f32(x, sigma, gamma, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(in) :: sigma
    real(c_float), intent(in) :: gamma
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_voigt_profile_f32(x, sigma, gamma, result, detail)
    else
      code = c_voigt_profile_f32(x, sigma, gamma, result)
    end if
    status = int(code)
  end subroutine rm_voigt_profile_f32

  subroutine rm_voigt_profile_dx_f64(x, sigma, gamma, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(in) :: sigma
    real(c_double), intent(in) :: gamma
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_voigt_profile_dx(x, sigma, gamma, result, detail)
    else
      code = c_voigt_profile_dx(x, sigma, gamma, result)
    end if
    status = int(code)
  end subroutine rm_voigt_profile_dx_f64

  subroutine rm_voigt_profile_dx_f32(x, sigma, gamma, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(in) :: sigma
    real(c_float), intent(in) :: gamma
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_voigt_profile_dx_f32(x, sigma, gamma, result, detail)
    else
      code = c_voigt_profile_dx_f32(x, sigma, gamma, result)
    end if
    status = int(code)
  end subroutine rm_voigt_profile_dx_f32

  subroutine rm_voigt_profile_dsigma_f64(x, sigma, gamma, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(in) :: sigma
    real(c_double), intent(in) :: gamma
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_voigt_profile_dsigma(x, sigma, gamma, result, detail)
    else
      code = c_voigt_profile_dsigma(x, sigma, gamma, result)
    end if
    status = int(code)
  end subroutine rm_voigt_profile_dsigma_f64

  subroutine rm_voigt_profile_dsigma_f32(x, sigma, gamma, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(in) :: sigma
    real(c_float), intent(in) :: gamma
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_voigt_profile_dsigma_f32(x, sigma, gamma, result, detail)
    else
      code = c_voigt_profile_dsigma_f32(x, sigma, gamma, result)
    end if
    status = int(code)
  end subroutine rm_voigt_profile_dsigma_f32

  subroutine rm_voigt_profile_dgamma_f64(x, sigma, gamma, result, status, detail)
    real(c_double), intent(in) :: x
    real(c_double), intent(in) :: sigma
    real(c_double), intent(in) :: gamma
    real(c_double), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_voigt_profile_dgamma(x, sigma, gamma, result, detail)
    else
      code = c_voigt_profile_dgamma(x, sigma, gamma, result)
    end if
    status = int(code)
  end subroutine rm_voigt_profile_dgamma_f64

  subroutine rm_voigt_profile_dgamma_f32(x, sigma, gamma, result, status, detail)
    real(c_float), intent(in) :: x
    real(c_float), intent(in) :: sigma
    real(c_float), intent(in) :: gamma
    real(c_float), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    integer(c_int32_t) :: code
    result = 0
    if (present(detail)) then
      code = c_voigt_profile_dgamma_f32(x, sigma, gamma, result, detail)
    else
      code = c_voigt_profile_dgamma_f32(x, sigma, gamma, result)
    end if
    status = int(code)
  end subroutine rm_voigt_profile_dgamma_f32

  !> Join the summary other into the summary into (the C library does the join).
  subroutine rm_summary_merge(into, other, call_status)
    type(rm_summary), intent(inout) :: into
    type(rm_summary), intent(in) :: other
    integer, intent(out) :: call_status
    call_status = int(c_summary_merge(into, other))
  end subroutine rm_summary_merge

  subroutine rm_sin_integral_u(x, result, status, correlation, detail)
    type(measured), intent(in) :: x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 'x'], inp=[x], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_sin_integral)
  end subroutine rm_sin_integral_u

  subroutine rm_sinh_integral_u(x, result, status, correlation, detail)
    type(measured), intent(in) :: x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 'x'], inp=[x], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_sinh_integral)
  end subroutine rm_sinh_integral_u

  subroutine rm_log_integral_u(x, result, status, correlation, detail)
    type(measured), intent(in) :: x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 'x'], inp=[x], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_log_integral)
  end subroutine rm_log_integral_u

  subroutine rm_log_integral_offset_u(x, result, status, correlation, detail)
    type(measured), intent(in) :: x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 'x'], inp=[x], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_log_integral_offset)
  end subroutine rm_log_integral_offset_u

  subroutine rm_polylog_u(s, x, result, status, correlation, detail)
    type(measured), intent(in) :: s, x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    real(c_double), intent(in), optional :: correlation(:, :)
    type(rm_error_detail), optional, intent(inout) :: detail
    call run_u(names=[character(len=8) :: 's', 'x'], inp=[s, x], res=result, &
               status=status, correlation=correlation, detail=detail, f=c_p_polylog)
  end subroutine rm_polylog_u

  subroutine rm_wright_omega_u(x, result, status, detail)
    type(measured), intent(in) :: x
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    type(c_measured_out) :: out
    integer :: pos
    character(len=8), parameter :: names(*) = [character(len=8) :: 'x']
    status = int(c_u_wright_omega( &
      c_measured(x%value, x%std_dev), out, detail))
    if (status /= 0) return
    result%value = out%value
    result%std_dev = out%std_dev
    result%note_kind = int(iand(out%note, 255_c_int32_t))
    pos = int(out%note/256_c_int32_t)
    if (pos >= 1 .and. pos <= size(names)) result%note_input = trim(names(pos))
  end subroutine rm_wright_omega_u

  subroutine rm_voigt_profile_u(x, sigma, gamma, result, status, detail)
    type(measured), intent(in) :: x, sigma, gamma
    type(measured_result), intent(out) :: result
    integer, intent(out) :: status
    type(rm_error_detail), optional, intent(inout) :: detail
    type(c_measured_out) :: out
    integer :: pos
    character(len=8), parameter :: names(*) = [character(len=8) :: 'x', 'sigma', 'gamma']
    status = int(c_u_voigt_profile( &
      c_measured(x%value, x%std_dev), c_measured(sigma%value, sigma%std_dev), c_measured(gamma%value, gamma%std_dev), out, detail))
    if (status /= 0) return
    result%value = out%value
    result%std_dev = out%std_dev
    result%note_kind = int(iand(out%note, 255_c_int32_t))
    pos = int(out%note/256_c_int32_t)
    if (pos >= 1 .and. pos <= size(names)) result%note_input = trim(names(pos))
  end subroutine rm_voigt_profile_u

end module ricemath_special
