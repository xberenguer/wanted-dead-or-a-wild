	.file	"wanted_presentation_timing_check.df4d4c9377a9d23a-cgu.0"
	.literal_position
	.literal .LCPI0_0, 65535
	.literal .LCPI0_1, .Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.5
	.literal .LCPI0_2, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI0_3, .Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.6
	.literal .LCPI0_4, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI0_5, 12292
	.literal .LCPI0_6, .Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.7
	.literal .LCPI0_7, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI0_8, 12586
	.text
	.section	.text._RNvMs1_NtCsjJ35ykBksse_12wanted_round19presentation_timersINtB5_9TimerPoolKj200_Kj93_E6removeCsjaD7I95nog0_32wanted_presentation_timing_check,"ax",@progbits
	.p2align	2
	.type	_RNvMs1_NtCsjJ35ykBksse_12wanted_round19presentation_timersINtB5_9TimerPoolKj200_Kj93_E6removeCsjaD7I95nog0_32wanted_presentation_timing_check,@function
_RNvMs1_NtCsjJ35ykBksse_12wanted_round19presentation_timersINtB5_9TimerPoolKj200_Kj93_E6removeCsjaD7I95nog0_32wanted_presentation_timing_check:
	entry	a1, 32
	l32r	a8, .LCPI0_0
	and	a10, a4, a8
	movi	a8, 511
	bgeu	a8, a10, .LBB0_1
	j	.LBB0_19
.LBB0_1:
	movi.n	a11, 24
	mull	a8, a10, a11
	add.n	a8, a2, a8
	l8ui	a9, a8, 19
	beqz	a9, .LBB0_17
	l32i.n	a9, a8, 12
	beq	a9, a5, .LBB0_3
	j	.LBB0_17
.LBB0_3:
	movi	a9, 146
	bgeu	a9, a3, .LBB0_4
	j	.LBB0_20
.LBB0_4:
	addx2	a9, a3, a2
	l32r	a10, .LCPI0_5
	add.n	a12, a9, a10
	l16ui	a10, a12, 0
	l32r	a13, .LCPI0_0
	beq	a10, a13, .LBB0_12
	l32r	a13, .LCPI0_0
	and	a13, a4, a13
	beq	a10, a13, .LBB0_12
	l32r	a13, .LCPI0_0
	movi	a14, 512
.LBB0_7:
	mov.n	a12, a10
	and	a10, a12, a13
	bgeu	a10, a14, .LBB0_18
	mull	a10, a10, a11
	add.n	a10, a2, a10
	l16ui	a10, a10, 16
	l32r	a15, .LCPI0_0
	beq	a10, a15, .LBB0_10
	l32r	a15, .LCPI0_0
	and	a15, a4, a15
	bne	a10, a15, .LBB0_7
.LBB0_10:
	l32r	a13, .LCPI0_0
	beq	a10, a13, .LBB0_17
	l32r	a10, .LCPI0_0
	and	a10, a12, a10
	mull	a10, a10, a11
	add.n	a10, a2, a10
	l16ui	a11, a8, 16
	s16i	a11, a10, 16
	j	.LBB0_14
.LBB0_12:
	l32r	a11, .LCPI0_0
	beq	a10, a11, .LBB0_17
	l16ui	a10, a8, 16
	s16i	a10, a12, 0
	l32r	a12, .LCPI0_0
.LBB0_14:
	l32r	a10, .LCPI0_0
	and	a10, a4, a10
	l32r	a11, .LCPI0_8
	add.n	a9, a9, a11
	l16ui	a11, a9, 0
	bne	a11, a10, .LBB0_16
	s16i	a12, a9, 0
.LBB0_16:
	movi.n	a9, 0
	s8i	a9, a8, 19
	addmi	a8, a2, 12288
	l32i.n	a9, a8, 0
	addi.n	a9, a9, -1
	s32i.n	a9, a8, 0
.LBB0_17:
	retw.n
.LBB0_18:
	movi	a11, 512
	l32r	a12, .LCPI0_6
	l32r	a8, .LCPI0_7
	callx8	a8
.LBB0_19:
	movi	a11, 512
	l32r	a12, .LCPI0_1
	l32r	a8, .LCPI0_2
	callx8	a8
.LBB0_20:
	movi	a11, 147
	l32r	a12, .LCPI0_3
	l32r	a8, .LCPI0_4
	mov.n	a10, a3
	callx8	a8
.Lfunc_end0:
	.size	_RNvMs1_NtCsjJ35ykBksse_12wanted_round19presentation_timersINtB5_9TimerPoolKj200_Kj93_E6removeCsjaD7I95nog0_32wanted_presentation_timing_check, .Lfunc_end0-_RNvMs1_NtCsjJ35ykBksse_12wanted_round19presentation_timersINtB5_9TimerPoolKj200_Kj93_E6removeCsjaD7I95nog0_32wanted_presentation_timing_check

	.literal_position
	.literal .LCPI1_0, 360224
	.section	.text._RNvMs1_NtCsjJ35ykBksse_12wanted_round19presentation_timersINtB5_9TimerPoolKj200_Kj93_E6removeCsjaD7I95nog0_32wanted_presentation_timing_check,"ax",@progbits
	.section	.text.wanted_current_lines_bytes,"ax",@progbits
	.global	wanted_current_lines_bytes
	.p2align	2
	.type	wanted_current_lines_bytes,@function
wanted_current_lines_bytes:
	entry	a1, 32
	l32r	a2, .LCPI1_0
	retw.n
.Lfunc_end1:
	.size	wanted_current_lines_bytes, .Lfunc_end1-wanted_current_lines_bytes

	.literal_position
	.literal .LCPI2_0, 298784
	.section	.text.wanted_current_lines_bytes,"ax",@progbits
	.section	.text.wanted_current_texts_bytes,"ax",@progbits
	.global	wanted_current_texts_bytes
	.p2align	2
	.type	wanted_current_texts_bytes,@function
wanted_current_texts_bytes:
	entry	a1, 32
	l32r	a2, .LCPI2_0
	retw.n
.Lfunc_end2:
	.size	wanted_current_texts_bytes, .Lfunc_end2-wanted_current_texts_bytes

	.section	.text.wanted_presentation_cursor_bytes,"ax",@progbits
	.global	wanted_presentation_cursor_bytes
	.p2align	2
	.type	wanted_presentation_cursor_bytes,@function
wanted_presentation_cursor_bytes:
	entry	a1, 32
	movi.n	a2, 32
	retw.n
.Lfunc_end3:
	.size	wanted_presentation_cursor_bytes, .Lfunc_end3-wanted_presentation_cursor_bytes

	.literal_position
	.literal .LCPI4_0, 33554431
	.literal .LCPI4_1, 2147483647
	.literal .LCPI4_2, 1048575
	.literal .LCPI4_3, 2146435072
	.literal .LCPI4_4, -1048576
	.literal .LCPI4_5, 2145386496
	.literal .LCPI4_6, -858993459
	.literal .LCPI4_7, 1431655765
	.literal .LCPI4_8, 858993459
	.literal .LCPI4_9, 252645135
	.literal .LCPI4_10, 16843009
	.literal .LCPI4_11, __floatunsidf
	.literal .LCPI4_12, __muldf3
	.literal .LCPI4_13, __adddf3
	.literal .LCPI4_14, memcpy
	.literal .LCPI4_15, memcpy
	.literal .LCPI4_16, memcpy
	.section	.text.wanted_presentation_cursor_bytes,"ax",@progbits
	.section	.text.wanted_presentation_delays,"ax",@progbits
	.global	wanted_presentation_delays
	.p2align	2
	.type	wanted_presentation_delays,@function
wanted_presentation_delays:
	entry	a1, 880
	s32i.n	a5, a1, 44
	s32i.n	a4, a1, 48
	l32r	a8, .LCPI4_0
	bgeu	a8, a2, .LBB4_1
	j	.LBB4_30
.LBB4_1:
	movi.n	a8, 1
	movi.n	a9, 0
	mov.n	a11, a8
	l32i.n	a10, a1, 48
	beq	a10, a9, .LBB4_3
	mov.n	a11, a9
.LBB4_3:
	l32r	a10, .LCPI4_1
	l32i.n	a12, a1, 44
	and	a10, a12, a10
	sub	a12, a10, a11
	l32r	a14, .LCPI4_2
	mov.n	a15, a8
	bltu	a12, a14, .LBB4_4
	j	.LBB4_19
.LBB4_4:
	mov.n	a11, a8
	l32i.n	a13, a1, 48
	bne	a13, a9, .LBB4_5
	j	.LBB4_20
.LBB4_5:
	mov.n	a13, a11
	beq	a12, a14, .LBB4_6
	j	.LBB4_21
.LBB4_6:
	mov.n	a12, a8
	l32i.n	a14, a1, 44
	blt	a14, a9, .LBB4_8
.LBB4_7:
	mov.n	a12, a9
.LBB4_8:
	l32r	a14, .LCPI4_3
	xor	a15, a10, a14
	l32i.n	a7, a1, 48
	or	a7, a7, a15
	mov.n	a15, a8
	beq	a7, a9, .LBB4_9
	j	.LBB4_22
.LBB4_9:
	and	a7, a13, a12
	mov.n	a13, a8
	blt	a14, a10, .LBB4_10
	j	.LBB4_23
.LBB4_10:
	or	a15, a7, a15
	beq	a10, a14, .LBB4_12
.LBB4_11:
	mov.n	a11, a13
.LBB4_12:
	or	a11, a15, a11
	l32r	a13, .LCPI4_4
	add.n	a10, a10, a13
	l32r	a13, .LCPI4_5
	bltu	a10, a13, .LBB4_14
	mov.n	a8, a9
.LBB4_14:
	and	a8, a8, a12
	or	a8, a11, a8
	bnez	a8, .LBB4_30
	movi.n	a11, 0
	movi.n	a4, 5
	movi.n	a7, 1
	movi.n	a8, 25
	mov.n	a9, a11
	j	.LBB4_17
.LBB4_16:
	addi.n	a9, a9, 1
	beq	a9, a8, .LBB4_24
.LBB4_17:
	ssr	a9
	srl	a10, a2
	and	a10, a10, a7
	beqz	a10, .LBB4_16
	l32r	a10, .LCPI4_6
	muluh	a10, a9, a10
	srli	a10, a10, 2
	mull	a10, a10, a4
	sub	a10, a9, a10
	ssl	a10
	sll	a10, a7
	or	a11, a10, a11
	j	.LBB4_16
.LBB4_19:
	mov.n	a15, a9
	mov.n	a11, a8
	l32i.n	a13, a1, 48
	beq	a13, a9, .LBB4_20
	j	.LBB4_5
.LBB4_20:
	mov.n	a11, a9
	mov.n	a13, a11
	bne	a12, a14, .LBB4_21
	j	.LBB4_6
.LBB4_21:
	mov.n	a13, a15
	mov.n	a12, a8
	l32i.n	a14, a1, 44
	blt	a14, a9, .LBB4_31
	j	.LBB4_7
.LBB4_31:
	j	.LBB4_8
.LBB4_22:
	mov.n	a15, a9
	and	a7, a13, a12
	mov.n	a13, a8
	bge	a14, a10, .LBB4_23
	j	.LBB4_10
.LBB4_23:
	mov.n	a13, a9
	or	a15, a7, a15
	beq	a10, a14, .LBB4_32
	j	.LBB4_11
.LBB4_32:
	j	.LBB4_12
.LBB4_24:
	s32i.n	a6, a1, 8
	movi.n	a6, 0
	s32i	a6, a1, 836
	s32i	a6, a1, 832
	s32i	a6, a1, 820
	s32i	a6, a1, 816
	s32i	a6, a1, 804
	s32i	a6, a1, 800
	s32i	a6, a1, 788
	s32i	a6, a1, 784
	s32i	a6, a1, 772
	s32i	a6, a1, 768
	s32i	a6, a1, 756
	s32i	a6, a1, 752
	s32i	a6, a1, 740
	s32i	a6, a1, 736
	s32i	a6, a1, 724
	s32i	a6, a1, 720
	s32i	a6, a1, 708
	s32i	a6, a1, 704
	s32i	a6, a1, 692
	s32i	a6, a1, 688
	s32i	a6, a1, 676
	s32i	a6, a1, 672
	s32i	a6, a1, 660
	s32i	a6, a1, 656
	s32i	a6, a1, 644
	s32i	a6, a1, 640
	s32i	a6, a1, 628
	s32i	a6, a1, 624
	s32i	a6, a1, 612
	s32i	a6, a1, 608
	s32i	a6, a1, 596
	s32i	a6, a1, 592
	s32i	a6, a1, 580
	s32i	a6, a1, 576
	s32i	a6, a1, 564
	s32i	a6, a1, 560
	s32i	a6, a1, 548
	s32i	a6, a1, 544
	s32i	a6, a1, 532
	s32i	a6, a1, 528
	s32i	a6, a1, 516
	s32i	a6, a1, 512
	s32i	a6, a1, 500
	s32i	a6, a1, 496
	s32i	a6, a1, 484
	s32i	a6, a1, 480
	s32i	a6, a1, 468
	s32i	a6, a1, 464
	s32i	a6, a1, 452
	s32i	a6, a1, 448
	movi	a8, 400
	s32i.n	a8, a1, 52
	movi.n	a8, 2
	s32i.n	a8, a1, 28
	movi	a8, 255
	s32i.n	a8, a1, 24
	l32r	a8, .LCPI4_11
	s32i.n	a8, a1, 20
	l32r	a8, .LCPI4_12
	s32i.n	a8, a1, 16
	l32r	a8, .LCPI4_13
	s32i.n	a8, a1, 12
	mov.n	a3, a6
	s32i.n	a6, a1, 32
	s32i.n	a2, a1, 40
	s32i.n	a7, a1, 36
	l32i.n	a5, a1, 32
	j	.LBB4_26
.LBB4_25:
	addi	a6, a6, 16
	addi.n	a3, a3, 1
	l32i.n	a8, a1, 52
	bne	a6, a8, .LBB4_26
	j	.LBB4_28
.LBB4_26:
	ssr	a3
	srl	a8, a2
	and	a8, a8, a7
	beqz	a8, .LBB4_25
	l32r	a8, .LCPI4_6
	muluh	a8, a3, a8
	srli	a8, a8, 2
	mull	a8, a8, a4
	sub	a8, a3, a8
	movi	a9, 448
	add.n	a9, a1, a9
	addi	a9, a9, 0
	add.n	a2, a9, a6
	s32i.n	a5, a2, 4
	s32i.n	a7, a2, 0
	ssl	a8
	l32i.n	a8, a1, 28
	sll	a8, a8
	addi.n	a8, a8, -1
	and	a8, a8, a11
	l32i.n	a9, a1, 24
	and	a8, a8, a9
	srli	a9, a8, 1
	l32r	a10, .LCPI4_7
	and	a9, a9, a10
	sub	a8, a8, a9
	l32r	a9, .LCPI4_8
	and	a10, a8, a9
	srli	a8, a8, 2
	and	a8, a8, a9
	add.n	a8, a10, a8
	srli	a9, a8, 4
	add.n	a8, a8, a9
	l32r	a9, .LCPI4_9
	and	a8, a8, a9
	l32r	a9, .LCPI4_10
	mull	a8, a8, a9
	extui	a10, a8, 24, 8
	mov.n	a7, a11
	l32i.n	a8, a1, 20
	callx8	a8
	mov.n	a12, a10
	mov.n	a13, a11
	l32i.n	a10, a1, 48
	l32i.n	a11, a1, 44
	l32i.n	a8, a1, 16
	callx8	a8
	mov.n	a12, a5
	mov.n	a13, a5
	l32i.n	a8, a1, 12
	callx8	a8
	s32i.n	a11, a2, 12
	mov.n	a11, a7
	l32i.n	a7, a1, 36
	s32i.n	a10, a2, 8
	l32i.n	a2, a1, 40
	j	.LBB4_25
.LBB4_28:
	movi	a8, 456
	add.n	a8, a1, a8
	l8ui	a6, a8, 0
	l32i	a2, a1, 452
	l32i	a3, a1, 448
	movi	a8, 448
	add.n	a8, a1, a8
	addi	a8, a8, 0
	addi.n	a11, a8, 9
	addi	a10, a1, 57
	movi	a12, 391
	l32r	a8, .LCPI4_14
	callx8	a8
	and	a8, a3, a2
	beqi	a8, -1, .LBB4_30
	movi	a8, 448
	add.n	a8, a1, a8
	addi	a5, a8, 0
	addi	a11, a1, 57
	movi	a4, 391
	l32r	a8, .LCPI4_15
	mov.n	a10, a5
	mov.n	a12, a4
	callx8	a8
	l32i.n	a8, a1, 8
	s32i.n	a2, a8, 4
	s32i.n	a3, a8, 0
	s8i	a6, a8, 8
	addi.n	a10, a8, 9
	l32r	a8, .LCPI4_16
	mov.n	a11, a5
	mov.n	a12, a4
	callx8	a8
	mov.n	a2, a7
	retw.n
.LBB4_30:
	movi.n	a7, 0
	mov.n	a2, a7
	retw.n
.Lfunc_end4:
	.size	wanted_presentation_delays, .Lfunc_end4-wanted_presentation_delays

	.literal_position
	.literal .LCPI5_0, _RNvMs1_NtCsjJ35ykBksse_12wanted_round19presentation_timersINtB5_9TimerPoolKj200_Kj93_E6removeCsjaD7I95nog0_32wanted_presentation_timing_check
	.literal .LCPI5_1, .Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.2
	.literal .LCPI5_2, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI5_3, 12292
	.literal .LCPI5_4, 65535
	.literal .LCPI5_5, .Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.4
	.literal .LCPI5_6, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI5_7, .Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.3
	.literal .LCPI5_8, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI5_9, __subdf3
	.literal .LCPI5_10, __ledf2
	.literal .LCPI5_11, _RNvMs1_NtCsjJ35ykBksse_12wanted_round19presentation_timersINtB5_9TimerPoolKj200_Kj93_E6removeCsjaD7I95nog0_32wanted_presentation_timing_check
	.section	.text.wanted_presentation_delays,"ax",@progbits
	.section	.text.wanted_presentation_timer_next,"ax",@progbits
	.global	wanted_presentation_timer_next
	.p2align	2
	.type	wanted_presentation_timer_next,@function
wanted_presentation_timer_next:
	entry	a1, 80
	mov.n	a7, a2
	l8ui	a8, a3, 24
	beqz	a8, .LBB5_2
	movi.n	a2, 0
	mov.n	a3, a8
	retw.n
.LBB5_2:
	l32i.n	a8, a3, 8
	movi.n	a6, 0
	s32i.n	a6, a3, 8
	movi.n	a9, 1
	s32i.n	a9, a1, 8
	and	a8, a8, a9
	l8ui	a5, a3, 25
	beqz	a8, .LBB5_4
	l32i.n	a13, a3, 16
	l16ui	a12, a3, 12
	l32r	a8, .LCPI5_0
	mov.n	a10, a7
	mov.n	a11, a5
	callx8	a8
.LBB5_4:
	s32i.n	a6, a1, 4
	movi	a8, 146
	bgeu	a8, a5, .LBB5_5
	j	.LBB5_19
.LBB5_5:
	s32i.n	a5, a1, 0
	addx2	a8, a5, a7
	l32r	a9, .LCPI5_3
	add.n	a8, a8, a9
	s32i.n	a8, a1, 24
	l32i.n	a8, a3, 4
	s32i.n	a8, a1, 20
	l32i.n	a8, a3, 0
	s32i.n	a8, a1, 16
	s32i.n	a3, a1, 28
	l32i.n	a11, a3, 20
	movi	a2, 511
	movi.n	a6, 24
	l32r	a8, .LCPI5_9
	s32i.n	a8, a1, 12
	movi.n	a4, 0
.LBB5_6:
	l32i.n	a8, a1, 24
	l16ui	a5, a8, 0
	mov.n	a8, a11
	beqz	a11, .LBB5_10
.LBB5_7:
	l32r	a9, .LCPI5_4
	and	a10, a5, a9
	beq	a10, a9, .LBB5_15
	l32r	a9, .LCPI5_4
	and	a10, a5, a9
	bgeu	a2, a10, .LBB5_9
	j	.LBB5_17
.LBB5_9:
	mull	a9, a10, a6
	add.n	a9, a7, a9
	l16ui	a5, a9, 16
	addi.n	a8, a8, -1
	bnez	a8, .LBB5_7
.LBB5_10:
	l32r	a8, .LCPI5_4
	and	a9, a5, a8
	beq	a9, a8, .LBB5_15
	addi.n	a11, a11, 1
	l32i.n	a8, a1, 28
	s32i.n	a11, a1, 32
	s32i.n	a11, a8, 20
	l32r	a8, .LCPI5_4
	and	a10, a5, a8
	bltu	a2, a10, .LBB5_18
	mull	a8, a10, a6
	add.n	a3, a7, a8
	l32i.n	a10, a3, 0
	l32i.n	a11, a3, 4
	l32i.n	a12, a1, 16
	l32i.n	a13, a1, 20
	l32i.n	a8, a1, 12
	callx8	a8
	s32i.n	a10, a3, 0
	s32i.n	a11, a3, 4
	l32r	a8, .LCPI5_10
	mov.n	a12, a4
	mov.n	a13, a4
	callx8	a8
	l32i.n	a11, a1, 32
	blt	a4, a10, .LBB5_6
	l32i.n	a13, a3, 12
	l8ui	a8, a3, 18
	bnei	a8, 1, .LBB5_16
	l32r	a8, .LCPI5_11
	mov.n	a10, a7
	l32i.n	a11, a1, 0
	mov.n	a12, a5
	callx8	a8
	l32i.n	a11, a1, 32
	j	.LBB5_6
.LBB5_15:
	l32i.n	a8, a1, 28
	l32i.n	a9, a1, 8
	s8i	a9, a8, 24
	l32i.n	a2, a1, 4
	mov.n	a3, a8
	retw.n
.LBB5_16:
	l32i.n	a2, a1, 8
	s8i	a2, a3, 18
	l32i.n	a8, a3, 8
	l32i.n	a9, a1, 28
	s32i.n	a13, a9, 16
	s16i	a5, a9, 12
	s32i.n	a2, a9, 8
	mov.n	a3, a8
	retw.n
.LBB5_17:
	movi	a11, 512
	l32r	a12, .LCPI5_5
	l32r	a8, .LCPI5_6
	callx8	a8
.LBB5_18:
	movi	a11, 512
	l32r	a12, .LCPI5_7
	l32r	a8, .LCPI5_8
	callx8	a8
.LBB5_19:
	movi	a11, 147
	l32r	a12, .LCPI5_1
	l32r	a8, .LCPI5_2
	mov.n	a10, a5
	callx8	a8
.Lfunc_end5:
	.size	wanted_presentation_timer_next, .Lfunc_end5-wanted_presentation_timer_next

	.literal_position
	.literal .LCPI6_0, 2147483647
	.literal .LCPI6_1, 1048575
	.literal .LCPI6_2, 2146435072
	.literal .LCPI6_3, -1048576
	.literal .LCPI6_4, 2145386496
	.literal .LCPI6_5, 16842751
	.literal .LCPI6_6, 12586
	.literal .LCPI6_7, 65535
	.literal .LCPI6_8, .Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.8
	.literal .LCPI6_9, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI6_10, 12292
	.literal .LCPI6_11, 12288
	.section	.text.wanted_presentation_timer_next,"ax",@progbits
	.section	.text.wanted_presentation_timer_schedule,"ax",@progbits
	.global	wanted_presentation_timer_schedule
	.p2align	2
	.type	wanted_presentation_timer_schedule,@function
wanted_presentation_timer_schedule:
	entry	a1, 32
	movi	a8, 255
	and	a9, a3, a8
	movi	a8, 146
	bgeu	a8, a9, .LBB6_2
	movi.n	a8, 0
	mov.n	a2, a8
	retw.n
.LBB6_2:
	movi.n	a10, 1
	movi.n	a8, 0
	mov.n	a12, a10
	beq	a4, a8, .LBB6_4
	mov.n	a12, a8
.LBB6_4:
	l32r	a11, .LCPI6_0
	and	a11, a5, a11
	sub	a13, a11, a12
	l32r	a15, .LCPI6_1
	mov.n	a7, a10
	bgeu	a13, a15, .LBB6_20
	mov.n	a12, a10
	beq	a4, a8, .LBB6_21
.LBB6_6:
	mov.n	a14, a12
	bne	a13, a15, .LBB6_22
.LBB6_7:
	mov.n	a13, a10
	blt	a5, a8, .LBB6_9
.LBB6_8:
	mov.n	a13, a8
.LBB6_9:
	l32r	a15, .LCPI6_2
	xor	a7, a11, a15
	or	a3, a4, a7
	mov.n	a7, a10
	bne	a3, a8, .LBB6_23
	and	a3, a14, a13
	mov.n	a14, a10
	bge	a15, a11, .LBB6_24
.LBB6_11:
	or	a7, a3, a7
	beq	a11, a15, .LBB6_13
.LBB6_12:
	mov.n	a12, a14
.LBB6_13:
	or	a12, a7, a12
	l32r	a14, .LCPI6_3
	add.n	a11, a11, a14
	l32r	a14, .LCPI6_4
	bltu	a11, a14, .LBB6_15
	mov.n	a10, a8
.LBB6_15:
	and	a10, a10, a13
	or	a10, a12, a10
	bnez	a10, .LBB6_19
	mov.n	a11, a8
	mov.n	a12, a8
.LBB6_17:
	add.n	a10, a2, a12
	l8ui	a13, a10, 19
	bnei	a13, 1, .LBB6_25
	addi.n	a11, a11, 1
	addi	a12, a12, 24
	l32r	a10, .LCPI6_11
	bne	a12, a10, .LBB6_17
.LBB6_19:
	mov.n	a2, a8
	retw.n
.LBB6_20:
	mov.n	a7, a8
	mov.n	a12, a10
	bne	a4, a8, .LBB6_6
.LBB6_21:
	mov.n	a12, a8
	mov.n	a14, a12
	beq	a13, a15, .LBB6_7
.LBB6_22:
	mov.n	a14, a7
	mov.n	a13, a10
	bge	a5, a8, .LBB6_8
	j	.LBB6_9
.LBB6_23:
	mov.n	a7, a8
	and	a3, a14, a13
	mov.n	a14, a10
	blt	a15, a11, .LBB6_11
.LBB6_24:
	mov.n	a14, a8
	or	a7, a3, a7
	bne	a11, a15, .LBB6_12
	j	.LBB6_13
.LBB6_25:
	l32i.n	a12, a10, 12
	beqi	a12, -1, .LBB6_19
	s32i.n	a5, a10, 4
	s32i.n	a4, a10, 0
	s32i.n	a6, a10, 8
	addi.n	a8, a12, 1
	s32i.n	a8, a10, 12
	l32r	a8, .LCPI6_5
	s32i.n	a8, a10, 16
	addx2	a9, a9, a2
	l32r	a8, .LCPI6_6
	add.n	a8, a9, a8
	l16ui	a10, a8, 0
	l32r	a12, .LCPI6_7
	beq	a10, a12, .LBB6_29
	movi	a9, 512
	bgeu	a10, a9, .LBB6_31
	movi.n	a9, 24
	mull	a9, a10, a9
	add.n	a9, a2, a9
	s16i	a11, a9, 16
	j	.LBB6_30
.LBB6_29:
	l32r	a10, .LCPI6_10
	add.n	a9, a9, a10
	s16i	a11, a9, 0
.LBB6_30:
	s16i	a11, a8, 0
	addmi	a8, a2, 12288
	l32i.n	a9, a8, 0
	addi.n	a9, a9, 1
	s32i.n	a9, a8, 0
	movi.n	a8, 1
	mov.n	a2, a8
	retw.n
.LBB6_31:
	movi	a11, 512
	l32r	a12, .LCPI6_8
	l32r	a8, .LCPI6_9
	callx8	a8
.Lfunc_end6:
	.size	wanted_presentation_timer_schedule, .Lfunc_end6-wanted_presentation_timer_schedule

	.literal_position
	.literal .LCPI7_0, 12880
	.section	.text.wanted_presentation_timer_schedule,"ax",@progbits
	.section	.text.wanted_presentation_timers_bytes,"ax",@progbits
	.global	wanted_presentation_timers_bytes
	.p2align	2
	.type	wanted_presentation_timers_bytes,@function
wanted_presentation_timers_bytes:
	entry	a1, 32
	l32r	a2, .LCPI7_0
	retw.n
.Lfunc_end7:
	.size	wanted_presentation_timers_bytes, .Lfunc_end7-wanted_presentation_timers_bytes

	.literal_position
	.literal .LCPI8_0, .Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.0
	.literal .LCPI8_1, 12288
	.literal .LCPI8_2, 12292
	.literal .LCPI8_3, memset
	.section	.text.wanted_presentation_timers_bytes,"ax",@progbits
	.section	.text.wanted_presentation_timers_init,"ax",@progbits
	.global	wanted_presentation_timers_init
	.p2align	2
	.type	wanted_presentation_timers_init,@function
wanted_presentation_timers_init:
	entry	a1, 32
	movi.n	a8, 0
	l32r	a14, .LCPI8_0
	l32i.n	a9, a14, 20
	l32i.n	a10, a14, 16
	l32i.n	a11, a14, 12
	l32i.n	a12, a14, 8
	l32i.n	a13, a14, 4
	l32i.n	a14, a14, 0
.LBB8_1:
	add.n	a15, a2, a8
	s32i.n	a9, a15, 20
	s32i.n	a10, a15, 16
	s32i.n	a11, a15, 12
	s32i.n	a12, a15, 8
	s32i.n	a13, a15, 4
	s32i.n	a14, a15, 0
	addi	a8, a8, 24
	l32r	a15, .LCPI8_1
	bne	a8, a15, .LBB8_1
	l32r	a8, .LCPI8_2
	add.n	a10, a2, a8
	movi	a11, 255
	movi	a12, 588
	l32r	a8, .LCPI8_3
	callx8	a8
	addmi	a8, a2, 12288
	movi.n	a9, 0
	s32i.n	a9, a8, 0
	retw.n
.Lfunc_end8:
	.size	wanted_presentation_timers_init, .Lfunc_end8-wanted_presentation_timers_init

	.type	.Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.0,@object
	.section	.rodata..Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.0,"a",@progbits
	.p2align	3, 0x0
.Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.0:
	.asciz	"\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\377\377\000"
	.space	4
	.size	.Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.0, 24

	.type	.Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.1,@object
	.section	.rodata.str1.1,"aMS",@progbits,1
.Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.1:
	.asciz	"/Users/xyz/Documents/Codex/2026-11-26/i-want-to-make-a-simulator/outputs/wanted-round/src/presentation_timers.rs"
	.size	.Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.1, 113

	.type	.Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.2,@object
	.section	.rodata..Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.2,"a",@progbits
	.p2align	2, 0x0
.Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.2:
	.word	.Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.1
	.asciz	"p\000\000\000\266\000\000\000\032\000\000"
	.size	.Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.2, 16

	.type	.Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.3,@object
	.section	.rodata..Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.3,"a",@progbits
	.p2align	2, 0x0
.Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.3:
	.word	.Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.1
	.asciz	"p\000\000\000\302\000\000\000\035\000\000"
	.size	.Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.3, 16

	.type	.Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.4,@object
	.section	.rodata..Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.4,"a",@progbits
	.p2align	2, 0x0
.Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.4:
	.word	.Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.1
	.asciz	"p\000\000\000\273\000\000\000\026\000\000"
	.size	.Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.4, 16

	.type	.Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.5,@object
	.section	.rodata..Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.5,"a",@progbits
	.p2align	2, 0x0
.Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.5:
	.word	.Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.1
	.asciz	"p\000\000\000\220\000\000\000\r\000\000"
	.size	.Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.5, 16

	.type	.Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.6,@object
	.section	.rodata..Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.6,"a",@progbits
	.p2align	2, 0x0
.Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.6:
	.word	.Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.1
	.asciz	"p\000\000\000\224\000\000\000\033\000\000"
	.size	.Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.6, 16

	.type	.Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.7,@object
	.section	.rodata..Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.7,"a",@progbits
	.p2align	2, 0x0
.Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.7:
	.word	.Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.1
	.asciz	"p\000\000\000\227\000\000\000\027\000\000"
	.size	.Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.7, 16

	.type	.Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.8,@object
	.section	.rodata..Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.8,"a",@progbits
	.p2align	2, 0x0
.Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.8:
	.word	.Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.1
	.asciz	"p\000\000\000\211\000\000\000\r\000\000"
	.size	.Lanon.8c9c912b2fb5921e5da4f7691d0b2ab9.8, 16

	.ident	"rustc version 1.97.0-nightly (8ea53bcd7 2026-07-08) (1.97.0.0)"
	.section	".note.GNU-stack","",@progbits
