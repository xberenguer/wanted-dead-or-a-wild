	.file	"wanted_text_xtensa_check.2a49fa0d379f07e7-cgu.0"
	.literal_position
	.literal .LCPI0_0, .Lanon.b2cac200eda99044ed7a149f15fa8ce5.6
	.literal .LCPI0_1, _RNvNtNtCsl0oeNk2RCTH_4core5slice5index16slice_index_fail
	.literal .LCPI0_2, 2127
	.literal .LCPI0_3, -2128
	.literal .LCPI0_4, _RNvXNtCs9Mx6SmzW0h0_12wanted_round11body_playerNtB2_11SliceReaderNtB2_6ReadAt13read_exact_at
	.literal .LCPI0_5, _RNvNtCs9Mx6SmzW0h0_12wanted_round11body_player14decode_raw_lz4
	.literal .LCPI0_6, .Lanon.b2cac200eda99044ed7a149f15fa8ce5.1
	.literal .LCPI0_7, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI0_8, .Lanon.b2cac200eda99044ed7a149f15fa8ce5.3
	.literal .LCPI0_9, _RNvNtNtCsl0oeNk2RCTH_4core5slice5index16slice_index_fail
	.literal .LCPI0_10, 2156535
	.literal .LCPI0_11, 4244475
	.literal .LCPI0_12, .Lanon.b2cac200eda99044ed7a149f15fa8ce5.4
	.literal .LCPI0_13, _RNvNtNtCsl0oeNk2RCTH_4core5slice5index16slice_index_fail
	.literal .LCPI0_14, .Lanon.b2cac200eda99044ed7a149f15fa8ce5.2
	.literal .LCPI0_15, _RNvNtNtCsl0oeNk2RCTH_4core9panicking11panic_const23panic_const_rem_by_zero
	.literal .LCPI0_16, _RNvNtCs9Mx6SmzW0h0_12wanted_round10win_assets12validate_rle
	.literal .LCPI0_17, .Lanon.b2cac200eda99044ed7a149f15fa8ce5.5
	.literal .LCPI0_18, _RNvNtNtCsl0oeNk2RCTH_4core5slice5index16slice_index_fail
	.text
	.section	.text._RNvMNtCs9Mx6SmzW0h0_12wanted_round10win_assetsINtB2_6PlayerNtNtB4_11body_player11SliceReaderE10line_pixelCs3D6oIsrT79z_24wanted_text_xtensa_check,"ax",@progbits
	.p2align	2
	.type	_RNvMNtCs9Mx6SmzW0h0_12wanted_round10win_assetsINtB2_6PlayerNtNtB4_11body_player11SliceReaderE10line_pixelCs3D6oIsrT79z_24wanted_text_xtensa_check,@function
_RNvMNtCs9Mx6SmzW0h0_12wanted_round10win_assetsINtB2_6PlayerNtNtB4_11body_player11SliceReaderE10line_pixelCs3D6oIsrT79z_24wanted_text_xtensa_check:
	entry	a1, 80
	mov.n	a15, a4
	mov.n	a4, a2
	l16ui	a8, a3, 444
	beqi	a8, 2, .LBB0_1
	j	.LBB0_24
.LBB0_1:
	movi.n	a8, 34
	bltu	a5, a8, .LBB0_2
	j	.LBB0_24
.LBB0_2:
	mov.n	a13, a7
	l32i	a2, a1, 80
	l32i	a11, a2, 76
	movi.n	a8, 9
	bltu	a11, a8, .LBB0_3
	j	.LBB0_31
.LBB0_3:
	movi.n	a14, 2
	beqz	a11, .LBB0_11
	addx8	a8, a11, a2
	movi.n	a7, 0
	mov.n	a9, a2
	j	.LBB0_6
.LBB0_5:
	l32r	a10, .LCPI0_2
	add.n	a7, a7, a10
	addi.n	a9, a9, 8
	beq	a9, a8, .LBB0_11
.LBB0_6:
	l32i.n	a10, a9, 0
	bnei	a10, 1, .LBB0_5
	l32i.n	a10, a9, 4
	bne	a10, a5, .LBB0_5
.LBB0_8:
	movi.n	a8, 3
	mull	a8, a15, a8
	add.n	a10, a7, a8
	l32i	a11, a2, 68
	bgeu	a11, a10, .LBB0_9
	j	.LBB0_33
.LBB0_9:
	sub	a12, a11, a10
	bltu	a14, a12, .LBB0_10
	j	.LBB0_34
.LBB0_10:
	l32i	a8, a2, 64
	add.n	a8, a8, a10
	l8ui	a9, a8, 1
	l8ui	a10, a8, 0
	l8ui	a8, a8, 2
	s32i.n	a8, a4, 16
	movi.n	a8, 31
	and	a8, a10, a8
	l32r	a11, .LCPI0_10
	mull	a8, a8, a11
	extui	a8, a8, 18, 14
	s32i.n	a8, a4, 12
	srli	a8, a9, 3
	mull	a8, a8, a11
	extui	a8, a8, 18, 14
	s32i.n	a8, a4, 4
	_slli	a8, a9, 8
	or	a8, a8, a10
	srli	a8, a8, 5
	movi.n	a9, 63
	and	a8, a8, a9
	l32r	a9, .LCPI0_11
	mull	a8, a8, a9
	extui	a8, a8, 20, 12
	s32i.n	a8, a4, 8
	movi.n	a8, 0
	s8i	a8, a4, 0
	retw.n
.LBB0_11:
	l32i	a10, a2, 72
	l32r	a8, .LCPI0_2
	mull	a7, a10, a8
	add.n	a11, a7, a8
	l32i	a12, a2, 68
	l32r	a8, .LCPI0_3
	bgeu	a8, a7, .LBB0_12
	j	.LBB0_32
.LBB0_12:
	bgeu	a12, a11, .LBB0_13
	j	.LBB0_32
.LBB0_13:
	l32i	a8, a3, 424
	bgeu	a5, a8, .LBB0_19
	movi.n	a8, 12
	mull	a8, a5, a8
	add.n	a9, a3, a8
	l32i.n	a12, a9, 20
	movi.n	a8, 3
	bltu	a13, a12, .LBB0_18
	s32i.n	a10, a1, 20
	l32i.n	a11, a9, 24
	l32r	a10, .LCPI0_2
	s32i.n	a11, a1, 24
	bltu	a10, a11, .LBB0_18
	s32i.n	a14, a1, 8
	s32i.n	a15, a1, 4
	l32i	a8, a2, 64
	s32i.n	a8, a1, 12
	addi	a8, a9, 16
	l32i.n	a11, a8, 0
	l32r	a8, .LCPI0_4
	mov.n	a10, a3
	mov.n	a13, a12
	mov.n	a12, a6
	s32i.n	a13, a1, 16
	callx8	a8
	beqz	a10, .LBB0_20
	movi.n	a8, 0
.LBB0_18:
	s8i	a8, a4, 1
	movi.n	a8, 1
	s8i	a8, a4, 0
	retw.n
.LBB0_19:
	mov.n	a8, a14
	s8i	a8, a4, 1
	movi.n	a8, 1
	s8i	a8, a4, 0
	retw.n
.LBB0_20:
	l32i.n	a8, a1, 12
	add.n	a13, a8, a7
	l32i.n	a15, a3, 8
	l32i.n	a8, a3, 12
	s32i.n	a8, a1, 0
	addi	a10, a1, 28
	l32r	a8, .LCPI0_5
	mov.n	a11, a6
	l32i.n	a12, a1, 16
	s32i.n	a13, a1, 16
	l32i.n	a6, a1, 24
	mov.n	a14, a6
	callx8	a8
	l8ui	a8, a1, 28
	beqi	a8, 1, .LBB0_25
	l32i.n	a8, a1, 32
	bne	a8, a6, .LBB0_25
	l32i	a13, a3, 432
	l32i	a12, a3, 428
	l16ui	a8, a3, 444
	bnei	a8, 1, .LBB0_26
	l32r	a8, .LCPI0_16
	l32i.n	a10, a1, 16
	mov.n	a11, a6
	callx8	a8
	bnez	a10, .LBB0_30
.LBB0_24:
	movi.n	a8, 6
	s8i	a8, a4, 1
	movi.n	a8, 1
	s8i	a8, a4, 0
	retw.n
.LBB0_25:
	movi.n	a8, 4
	s8i	a8, a4, 1
	movi.n	a8, 1
	s8i	a8, a4, 0
	retw.n
.LBB0_26:
	mull	a8, a12, a13
	movi.n	a9, 3
	mull	a8, a8, a9
	bne	a6, a8, .LBB0_30
	l32i.n	a10, a1, 20
	bgeui	a10, 8, .LBB0_35
	addx8	a8, a10, a2
	s32i.n	a5, a8, 4
	movi.n	a9, 1
	s32i.n	a9, a8, 0
	l32i	a8, a2, 76
	l32i.n	a15, a1, 4
	l32i.n	a14, a1, 8
	beqz	a8, .LBB0_36
	addi.n	a9, a10, 1
	remu	a8, a9, a8
	s32i	a8, a2, 72
	j	.LBB0_8
.LBB0_30:
	movi.n	a8, 5
	s8i	a8, a4, 1
	movi.n	a8, 1
	s8i	a8, a4, 0
	retw.n
.LBB0_31:
	movi.n	a10, 0
	movi.n	a12, 8
	l32r	a13, .LCPI0_0
	l32r	a8, .LCPI0_1
	callx8	a8
.LBB0_32:
	l32r	a13, .LCPI0_17
	l32r	a8, .LCPI0_18
	mov.n	a10, a7
	callx8	a8
.LBB0_33:
	l32r	a13, .LCPI0_12
	l32r	a8, .LCPI0_13
	mov.n	a12, a11
	callx8	a8
.LBB0_34:
	movi.n	a10, 0
	movi.n	a11, 3
	l32r	a13, .LCPI0_8
	l32r	a8, .LCPI0_9
	callx8	a8
.LBB0_35:
	movi.n	a11, 8
	l32r	a12, .LCPI0_6
	l32r	a8, .LCPI0_7
	callx8	a8
.LBB0_36:
	l32r	a10, .LCPI0_14
	l32r	a8, .LCPI0_15
	callx8	a8
.Lfunc_end0:
	.size	_RNvMNtCs9Mx6SmzW0h0_12wanted_round10win_assetsINtB2_6PlayerNtNtB4_11body_player11SliceReaderE10line_pixelCs3D6oIsrT79z_24wanted_text_xtensa_check, .Lfunc_end0-_RNvMNtCs9Mx6SmzW0h0_12wanted_round10win_assetsINtB2_6PlayerNtNtB4_11body_player11SliceReaderE10line_pixelCs3D6oIsrT79z_24wanted_text_xtensa_check

	.section	.text._RNvNtCs9Mx6SmzW0h0_12wanted_round10win_assets12validate_rle,"ax",@progbits
	.p2align	2
	.type	_RNvNtCs9Mx6SmzW0h0_12wanted_round10win_assets12validate_rle,@function
_RNvNtCs9Mx6SmzW0h0_12wanted_round10win_assets12validate_rle:
	entry	a1, 32
	movi.n	a9, 0
	movi.n	a8, 1
	mov.n	a10, a9
	beqz	a5, .LBB1_10
	mov.n	a10, a9
	beqz	a4, .LBB1_10
	movi.n	a11, 0
	movi	a12, 127
	movi.n	a13, 3
	mov.n	a14, a11
	mov.n	a10, a11
.LBB1_3:
	addi.n	a14, a14, 1
	mov.n	a15, a11
	j	.LBB1_5
.LBB1_4:
	bgeu	a15, a4, .LBB1_9
.LBB1_5:
	bgeu	a10, a3, .LBB1_13
	add.n	a7, a2, a10
	l8ui	a6, a7, 0
	and	a7, a6, a12
	addi.n	a7, a7, 1
	add.n	a15, a15, a7
	bltu	a4, a15, .LBB1_13
	sext	a6, a6, 7
	addi.n	a10, a10, 1
	bltz	a6, .LBB1_4
	mull	a7, a7, a13
	add.n	a10, a7, a10
	bgeu	a3, a10, .LBB1_4
	j	.LBB1_13
.LBB1_9:
	bne	a14, a5, .LBB1_3
.LBB1_10:
	beq	a10, a3, .LBB1_12
	movi.n	a9, 1
.LBB1_12:
	and	a2, a9, a8
	retw.n
.LBB1_13:
	mov.n	a9, a8
	and	a2, a9, a8
	retw.n
.Lfunc_end1:
	.size	_RNvNtCs9Mx6SmzW0h0_12wanted_round10win_assets12validate_rle, .Lfunc_end1-_RNvNtCs9Mx6SmzW0h0_12wanted_round10win_assets12validate_rle

	.literal_position
	.literal .LCPI2_0, 36032
	.section	.text._RNvNtCs9Mx6SmzW0h0_12wanted_round10win_assets12validate_rle,"ax",@progbits
	.section	.text.wanted_line_actor_bytes,"ax",@progbits
	.global	wanted_line_actor_bytes
	.p2align	2
	.type	wanted_line_actor_bytes,@function
wanted_line_actor_bytes:
	entry	a1, 32
	l32r	a2, .LCPI2_0
	retw.n
.Lfunc_end2:
	.size	wanted_line_actor_bytes, .Lfunc_end2-wanted_line_actor_bytes

	.literal_position
	.literal .LCPI3_0, _RNvMs_NtCs9Mx6SmzW0h0_12wanted_round17line_presentationNtB4_5Actor18next_command_event
	.section	.text.wanted_line_actor_bytes,"ax",@progbits
	.section	.text.wanted_line_command,"ax",@progbits
	.global	wanted_line_command
	.p2align	2
	.type	wanted_line_command,@function
wanted_line_command:
	entry	a1, 32
	mov.n	a10, a2
	l32r	a8, .LCPI3_0
	callx8	a8
	movi.n	a8, -1
	xor	a8, a10, a8
	movi.n	a9, 1
	and	a2, a8, a9
	retw.n
.Lfunc_end3:
	.size	wanted_line_command, .Lfunc_end3-wanted_line_command

	.literal_position
	.literal .LCPI4_0, memset
	.literal .LCPI4_1, _RNvXNtCs9Mx6SmzW0h0_12wanted_round11body_playerNtB2_11SliceReaderNtB2_6ReadAt13read_exact_at
	.literal .LCPI4_2, 1414873431
	.literal .LCPI4_3, 827868744
	.literal .LCPI4_4, _RNvNtCs9Mx6SmzW0h0_12wanted_round10win_assets5dword
	.literal .LCPI4_5, _RNvNtCs9Mx6SmzW0h0_12wanted_round10win_assets5dword
	.literal .LCPI4_6, _RNvNtCs9Mx6SmzW0h0_12wanted_round10win_assets5dword
	.literal .LCPI4_7, 65535
	.literal .LCPI4_8, _RNvNtCs9Mx6SmzW0h0_12wanted_round10win_assets5dword
	.literal .LCPI4_9, _RNvNtCs9Mx6SmzW0h0_12wanted_round10win_assets5dword
	.literal .LCPI4_10, _RNvNtCs9Mx6SmzW0h0_12wanted_round10win_assets5dword
	.literal .LCPI4_11, _RNvNtCs9Mx6SmzW0h0_12wanted_round10win_assets5dword
	.literal .LCPI4_12, _RNvXNtCs9Mx6SmzW0h0_12wanted_round11body_playerNtB2_11SliceReaderNtB2_6ReadAt13read_exact_at
	.literal .LCPI4_13, memset
	.literal .LCPI4_14, _RNvXNtCs9Mx6SmzW0h0_12wanted_round11body_playerNtB2_11SliceReaderNtB2_6ReadAt13read_exact_at
	.literal .LCPI4_15, _RNvNtCs9Mx6SmzW0h0_12wanted_round10win_assets5dword
	.literal .LCPI4_16, _RNvNtCs9Mx6SmzW0h0_12wanted_round10win_assets5dword
	.literal .LCPI4_17, _RNvNtCs9Mx6SmzW0h0_12wanted_round10win_assets5dword
	.literal .LCPI4_18, memcpy
	.literal .LCPI4_19, 4253
	.literal .LCPI4_20, -159521587
	.literal .LCPI4_21, 35946
	.literal .LCPI4_22, __ltdf2
	.literal .LCPI4_23, 35945
	.literal .LCPI4_24, __truncdfsf2
	.literal .LCPI4_25, 217156
	.literal .LCPI4_26, 2147483647
	.literal .LCPI4_27, 2139095039
	.literal .LCPI4_28, 2139095040
	.literal .LCPI4_29, -822083584
	.literal .LCPI4_30, -2147483648
	.literal .LCPI4_31, 1325400063
	.literal .LCPI4_32, 1065353216
	.literal .LCPI4_33, __divsf3
	.literal .LCPI4_34, 1056964608
	.literal .LCPI4_35, 0
	.literal .LCPI4_36, 1144078336
	.literal .LCPI4_37, -1090519040
	.literal .LCPI4_38, 1107820544
	.literal .LCPI4_39, _RNvMNtCs9Mx6SmzW0h0_12wanted_round10win_assetsINtB2_6PlayerNtNtB4_11body_player11SliceReaderE10line_pixelCs3D6oIsrT79z_24wanted_text_xtensa_check
	.literal .LCPI4_40, 1132462080
	.literal .LCPI4_41, 1333788671
	.literal .LCPI4_42, _RNvMNtCs9Mx6SmzW0h0_12wanted_round10win_assetsINtB2_6PlayerNtNtB4_11body_player11SliceReaderE10line_pixelCs3D6oIsrT79z_24wanted_text_xtensa_check
	.literal .LCPI4_43, _RNvMNtCs9Mx6SmzW0h0_12wanted_round10win_assetsINtB2_6PlayerNtNtB4_11body_player11SliceReaderE10line_pixelCs3D6oIsrT79z_24wanted_text_xtensa_check
	.literal .LCPI4_44, _RNvMNtCs9Mx6SmzW0h0_12wanted_round10win_assetsINtB2_6PlayerNtNtB4_11body_player11SliceReaderE10line_pixelCs3D6oIsrT79z_24wanted_text_xtensa_check
	.literal .LCPI4_45, 32768
	.literal .LCPI4_46, _RNvMs1_NtCs9Mx6SmzW0h0_12wanted_round10win_assetsNtB5_8LinePose5alpha
	.literal .LCPI4_47, 1132396544
	.literal .LCPI4_48, .Lanon.b2cac200eda99044ed7a149f15fa8ce5.7
	.literal .LCPI4_49, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI4_50, _RNvNtCs9Mx6SmzW0h0_12wanted_round10win_assets4over
	.section	.text.wanted_line_command,"ax",@progbits
	.section	.text.wanted_line_draw,"ax",@progbits
	.global	wanted_line_draw
	.p2align	2
	.type	wanted_line_draw,@function
wanted_line_draw:
	entry	a1, 1184
	s32i	a3, a1, 196
	mov.n	a3, a2
	s32i	a5, a1, 652
	s32i	a4, a1, 648
	movi	a8, 656
	add.n	a8, a1, a8
	addi	a5, a8, 0
	movi.n	a2, 0
	movi.n	a4, 64
	l32r	a8, .LCPI4_0
	mov.n	a10, a5
	mov.n	a11, a2
	mov.n	a12, a4
	callx8	a8
	movi	a8, 648
	add.n	a8, a1, a8
	addi	a10, a8, 0
	l32r	a8, .LCPI4_1
	mov.n	a11, a2
	mov.n	a12, a5
	mov.n	a13, a4
	callx8	a8
	bnez	a10, .LBB4_17
	l32i	a8, a1, 660
	l32i	a9, a1, 656
	l32r	a10, .LCPI4_2
	xor	a9, a9, a10
	l32r	a10, .LCPI4_3
	xor	a8, a8, a10
	or	a8, a9, a8
	bnez	a8, .LBB4_17
	movi	a8, 668
	add.n	a8, a1, a8
	l16ui	a8, a8, 0
	beqi	a8, 1, .LBB4_3
	j	.LBB4_17
.LBB4_3:
	movi	a8, 656
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi.n	a11, 64
	movi.n	a12, 8
	l32r	a8, .LCPI4_4
	callx8	a8
	l32i	a8, a1, 652
	beq	a10, a8, .LBB4_4
	j	.LBB4_17
.LBB4_4:
	movi	a8, 656
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi.n	a11, 64
	movi.n	a12, 24
	l32r	a8, .LCPI4_5
	callx8	a8
	beqi	a10, 64, .LBB4_5
	j	.LBB4_17
.LBB4_5:
	movi	a8, 656
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi.n	a11, 64
	movi.n	a12, 56
	l32r	a8, .LCPI4_6
	callx8	a8
	beqi	a10, 12, .LBB4_6
	j	.LBB4_17
.LBB4_6:
	movi	a8, 670
	add.n	a8, a1, a8
	l16ui	a11, a8, 0
	movi	a8, 678
	add.n	a8, a1, a8
	l16ui	a10, a8, 0
	movi	a8, 676
	add.n	a8, a1, a8
	l16ui	a14, a8, 0
	movi	a8, 674
	add.n	a8, a1, a8
	l16ui	a13, a8, 0
	movi	a8, 672
	add.n	a8, a1, a8
	l16ui	a12, a8, 0
	beqi	a11, 2, .LBB4_12
	beqi	a11, 1, .LBB4_8
	j	.LBB4_17
.LBB4_8:
	movi	a8, 96
	beq	a12, a8, .LBB4_9
	j	.LBB4_17
.LBB4_9:
	beq	a13, a8, .LBB4_10
	j	.LBB4_17
.LBB4_10:
	l32r	a8, .LCPI4_7
	and	a8, a14, a8
	movi.n	a9, 30
	bne	a8, a9, .LBB4_17
	movi.n	a8, 25
	beq	a10, a8, .LBB4_16
	j	.LBB4_17
.LBB4_12:
	movi	a8, 709
	bne	a12, a8, .LBB4_17
	bnei	a13, 1, .LBB4_17
	l32r	a8, .LCPI4_7
	and	a8, a14, a8
	bnez	a8, .LBB4_17
	movi.n	a8, 34
	bne	a10, a8, .LBB4_17
.LBB4_16:
	s32i	a10, a1, 188
	movi	a8, 656
	add.n	a8, a1, a8
	addi	a5, a8, 0
	movi.n	a4, 64
	s32i	a12, a1, 168
	movi.n	a12, 28
	l32r	a8, .LCPI4_8
	mov.n	a10, a5
	s32i	a11, a1, 172
	mov.n	a11, a4
	s32i	a13, a1, 164
	s32i	a14, a1, 160
	callx8	a8
	s32i	a10, a1, 192
	movi.n	a12, 32
	l32r	a8, .LCPI4_9
	mov.n	a10, a5
	mov.n	a11, a4
	callx8	a8
	s32i	a10, a1, 184
	movi.n	a12, 36
	l32r	a8, .LCPI4_10
	mov.n	a10, a5
	mov.n	a11, a4
	callx8	a8
	s32i	a10, a1, 180
	movi.n	a12, 40
	l32r	a8, .LCPI4_11
	mov.n	a10, a5
	l32i	a5, a1, 188
	mov.n	a11, a4
	callx8	a8
	l32i	a9, a1, 192
	s32i	a10, a1, 176
	l32i	a8, a1, 184
	beqz	a8, .LBB4_18
.LBB4_17:
	retw.n
.LBB4_18:
	movi.n	a8, 12
	mull	a8, a5, a8
	s32i	a8, a1, 184
	addi	a8, a8, 64
	bltu	a9, a8, .LBB4_17
	l32i	a8, a1, 652
	bltu	a8, a9, .LBB4_17
	movi	a8, 648
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi.n	a12, 1
	movi.n	a5, 0
	l32r	a8, .LCPI4_12
	l32i	a11, a1, 192
	s32i	a12, a1, 148
	mov.n	a13, a5
	callx8	a8
	bnez	a10, .LBB4_17
	movi	a8, 1196
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 104
	movi	a8, 1192
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 92
	movi	a8, 1188
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 100
	movi	a8, 1184
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 96
	movi	a8, 720
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi	a12, 408
	l32r	a8, .LCPI4_13
	s32i	a10, a1, 156
	mov.n	a11, a5
	callx8	a8
	movi	a8, 1136
	add.n	a8, a1, a8
	s32i.n	a5, a8, 0
	movi	a8, 1132
	add.n	a8, a1, a8
	s32i.n	a5, a8, 0
	movi	a8, 1128
	add.n	a8, a1, a8
	s32i.n	a5, a8, 0
	movi.n	a8, 12
	s32i	a8, a1, 152
	l32r	a8, .LCPI4_14
	s32i	a8, a1, 128
	l32r	a8, .LCPI4_15
	s32i	a8, a1, 120
	movi.n	a8, 4
	s32i	a8, a1, 116
	l32r	a8, .LCPI4_16
	s32i	a8, a1, 112
	movi.n	a8, 8
	s32i	a8, a1, 124
	l32r	a8, .LCPI4_17
	s32i	a8, a1, 108
	s32i	a5, a1, 144
	mov.n	a4, a5
.LBB4_22:
	l32i	a8, a1, 184
	bne	a8, a4, .LBB4_23
	j	.LBB4_31
.LBB4_23:
	addi	a11, a4, 64
	movi	a8, 648
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi	a8, 1128
	add.n	a8, a1, a8
	addi	a12, a8, 0
	l32i	a13, a1, 152
	l32i	a8, a1, 128
	callx8	a8
	bnez	a10, .LBB4_17
	movi	a8, 1128
	add.n	a8, a1, a8
	addi	a5, a8, 0
	s32i	a5, a1, 132
	mov.n	a10, a5
	s32i	a4, a1, 140
	l32i	a4, a1, 152
	mov.n	a11, a4
	l32i	a12, a1, 144
	l32i	a8, a1, 120
	callx8	a8
	s32i	a10, a1, 136
	mov.n	a10, a5
	mov.n	a11, a4
	l32i	a12, a1, 116
	l32i	a8, a1, 112
	callx8	a8
	mov.n	a5, a10
	l32i	a10, a1, 132
	mov.n	a11, a4
	l32i	a4, a1, 140
	l32i	a12, a1, 124
	l32i	a8, a1, 108
	callx8	a8
	l32i	a11, a1, 136
	l32i	a8, a1, 156
	s32i.n	a10, a8, 8
	s32i.n	a5, a8, 4
	s32i.n	a11, a8, 0
	l32i	a8, a1, 192
	bgeu	a11, a8, .LBB4_25
	j	.LBB4_17
.LBB4_25:
	addi.n	a8, a5, -1
	l32i	a9, a1, 180
	bltu	a8, a9, .LBB4_26
	j	.LBB4_17
.LBB4_26:
	addi.n	a8, a10, -1
	l32i	a9, a1, 176
	bltu	a8, a9, .LBB4_27
	j	.LBB4_17
.LBB4_27:
	add.n	a8, a5, a11
	l32i	a9, a1, 148
	bltu	a8, a5, .LBB4_29
	l32i	a9, a1, 144
.LBB4_29:
	bnez	a9, .LBB4_17
	l32i	a9, a1, 156
	addi.n	a9, a9, 12
	s32i	a9, a1, 156
	addi.n	a4, a4, 12
	l32i	a9, a1, 652
	bltu	a9, a8, .LBB4_268
	j	.LBB4_22
.LBB4_268:
	j	.LBB4_17
.LBB4_31:
	l32i	a4, a1, 648
	l32i	a5, a1, 652
	movi	a8, 200
	add.n	a8, a1, a8
	addi	a8, a8, 0
	addi	a10, a8, 16
	movi	a8, 720
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi	a12, 408
	l32r	a8, .LCPI4_18
	callx8	a8
	l32i	a8, a1, 160
	movi	a9, 646
	add.n	a9, a1, a9
	s16i	a8, a9, 0
	l32i	a8, a1, 172
	movi	a9, 644
	add.n	a9, a1, a9
	s16i	a8, a9, 0
	l32i	a8, a1, 176
	s32i	a8, a1, 640
	l32i	a8, a1, 180
	s32i	a8, a1, 636
	l32i	a8, a1, 164
	s32i	a8, a1, 632
	l32i	a8, a1, 168
	s32i	a8, a1, 628
	l32i	a8, a1, 188
	s32i	a8, a1, 624
	movi.n	a2, 0
	s32i	a2, a1, 212
	movi.n	a8, 1
	s32i	a8, a1, 192
	s32i	a8, a1, 208
	s32i	a5, a1, 204
	s32i	a4, a1, 200
	l32r	a8, .LCPI4_19
	bltu	a8, a7, .LBB4_32
	j	.LBB4_17
.LBB4_32:
	s32i	a2, a1, 792
	s32i	a6, a1, 784
	s32i	a2, a1, 776
	s32i	a2, a1, 768
	s32i	a2, a1, 760
	s32i	a2, a1, 752
	s32i	a2, a1, 744
	s32i	a2, a1, 736
	s32i	a2, a1, 728
	s32i	a2, a1, 720
	s32i	a7, a1, 788
	l32r	a8, .LCPI4_20
	muluh	a8, a7, a8
	srli	a8, a8, 11
	l32i	a9, a1, 124
	minu	a8, a8, a9
	s32i	a8, a1, 796
	l32r	a8, .LCPI4_21
	add.n	a8, a3, a8
	l8ui	a8, a8, 0
	l32i	a9, a1, 192
	and	a8, a8, a9
	beqz	a8, .LBB4_17
	movi	a8, 1304
	add.n	a8, a3, a8
	l32i.n	a10, a8, 0
	movi	a8, 1308
	add.n	a8, a3, a8
	l32i.n	a11, a8, 0
	movi.n	a7, 0
	l32r	a8, .LCPI4_22
	mov.n	a12, a7
	mov.n	a13, a7
	callx8	a8
	blt	a10, a7, .LBB4_35
	l32i	a8, a1, 192
	j	.LBB4_36
.LBB4_35:
	movi.n	a8, -1
.LBB4_36:
	s32i	a8, a1, 188
	l32r	a8, .LCPI4_23
	add.n	a8, a3, a8
	l8ui	a8, a8, 0
	l32i	a2, a1, 192
	beqi	a8, 1, .LBB4_37
	j	.LBB4_17
.LBB4_37:
	movi	a8, 1296
	add.n	a8, a3, a8
	l32i.n	a10, a8, 0
	movi	a8, 1300
	add.n	a8, a3, a8
	l32i.n	a11, a8, 0
	l32r	a8, .LCPI4_24
	callx8	a8
	s32i	a10, a1, 192
	l32r	a8, .LCPI4_25
	l32i	a9, a1, 104
	bgeu	a9, a8, .LBB4_39
	mov.n	a2, a7
	retw.n
.LBB4_39:
	l32i	a8, a1, 196
	lsi	f8, a8, 0
	ssi	f8, a1, 184
	rfr	a8, f8
	l32r	a9, .LCPI4_26
	and	a8, a8, a9
	l32r	a9, .LCPI4_27
	bge	a9, a8, .LBB4_41
	mov.n	a2, a7
	retw.n
.LBB4_41:
	l32i	a8, a1, 196
	lsi	f8, a8, 4
	ssi	f8, a1, 180
	rfr	a8, f8
	l32r	a9, .LCPI4_26
	and	a8, a8, a9
	l32r	a9, .LCPI4_27
	bge	a9, a8, .LBB4_43
	mov.n	a2, a7
	retw.n
.LBB4_43:
	l32i	a8, a1, 196
	lsi	f8, a8, 8
	ssi	f8, a1, 176
	rfr	a8, f8
	l32r	a9, .LCPI4_26
	and	a8, a8, a9
	l32r	a9, .LCPI4_27
	bge	a9, a8, .LBB4_45
	mov.n	a2, a7
	retw.n
.LBB4_45:
	l32i	a8, a1, 196
	lsi	f8, a8, 12
	ssi	f8, a1, 172
	rfr	a8, f8
	l32r	a9, .LCPI4_26
	and	a8, a8, a9
	l32r	a9, .LCPI4_27
	bge	a9, a8, .LBB4_47
	mov.n	a2, a7
	retw.n
.LBB4_47:
	l32i	a8, a1, 196
	lsi	f8, a8, 16
	ssi	f8, a1, 164
	rfr	a8, f8
	l32r	a9, .LCPI4_26
	and	a8, a8, a9
	l32r	a9, .LCPI4_27
	bge	a9, a8, .LBB4_49
	mov.n	a2, a7
	retw.n
.LBB4_49:
	l32i	a8, a1, 196
	lsi	f8, a8, 20
	ssi	f8, a1, 140
	rfr	a8, f8
	l32r	a9, .LCPI4_26
	and	a8, a8, a9
	l32r	a9, .LCPI4_27
	mov.n	a2, a7
	bge	a9, a8, .LBB4_50
	j	.LBB4_17
.LBB4_50:
	lsi	f8, a1, 172
	lsi	f9, a1, 164
	mul.s	f8, f8, f9
	lsi	f9, a1, 176
	lsi	f10, a1, 140
	mul.s	f9, f9, f10
	sub.s	f8, f9, f8
	rfr	a9, f8
	l32r	a8, .LCPI4_26
	s32i	a9, a1, 196
	and	a9, a9, a8
	movi.n	a2, 0
	movi.n	a8, 1
	l32r	a10, .LCPI4_28
	mov.n	a11, a8
	bne	a9, a10, .LBB4_54
	mov.n	a12, a8
	bne	a9, a2, .LBB4_55
.LBB4_52:
	or	a11, a12, a11
	bge	a10, a9, .LBB4_56
.LBB4_53:
	or	a8, a11, a8
	bnez	a8, .LBB4_17
	j	.LBB4_57
.LBB4_54:
	mov.n	a11, a2
	mov.n	a12, a8
	beq	a9, a2, .LBB4_52
.LBB4_55:
	mov.n	a12, a2
	or	a11, a12, a11
	blt	a10, a9, .LBB4_53
.LBB4_56:
	mov.n	a8, a2
	or	a8, a11, a8
	bnez	a8, .LBB4_17
.LBB4_57:
	l32r	a8, .LCPI4_29
	wfr	f9, a8
	l32r	a5, .LCPI4_30
	lsi	f8, a1, 180
	ssi	f9, a1, 160
	ult.s	b0, f8, f9
	mov.n	a8, a5
	bt	b0, .LBB4_59
	lsi	f8, a1, 180
	trunc.s	a8, f8, 0
.LBB4_59:
	l32r	a9, .LCPI4_31
	wfr	f9, a9
	l32r	a4, .LCPI4_26
	lsi	f8, a1, 180
	ssi	f9, a1, 156
	ule.s	b0, f8, f9
	mov.n	a9, a4
	bf	b0, .LBB4_61
	mov.n	a9, a8
.LBB4_61:
	movi.n	a8, 0
	lsi	f8, a1, 180
	un.s	b0, f8, f8
	mov.n	a13, a8
	bt	b0, .LBB4_62
	j	.LBB4_209
.LBB4_62:
	addi.n	a9, a13, 1
	movi.n	a2, 1
	mov.n	a10, a2
	blt	a9, a13, .LBB4_63
	j	.LBB4_210
.LBB4_63:
	s32i	a4, a1, 168
	bne	a10, a8, .LBB4_64
	j	.LBB4_211
.LBB4_64:
	float.s	f9, a13, 0
	lsi	f8, a1, 180
	ule.s	b0, f8, f9
	bf	b0, .LBB4_66
.LBB4_65:
	s32i	a13, a1, 168
.LBB4_66:
	lsi	f8, a1, 180
	lsi	f10, a1, 172
	add.s	f8, f8, f10
	lsi	f10, a1, 160
	ult.s	b0, f8, f10
	mov.n	a9, a5
	bt	b0, .LBB4_67
	j	.LBB4_212
.LBB4_67:
	lsi	f10, a1, 156
	ule.s	b0, f8, f10
	mov.n	a10, a4
	bf	b0, .LBB4_68
	j	.LBB4_213
.LBB4_68:
	un.s	b0, f8, f8
	mov.n	a15, a8
	bt	b0, .LBB4_69
	j	.LBB4_214
.LBB4_69:
	addi.n	a9, a15, 1
	mov.n	a10, a2
	blt	a9, a15, .LBB4_70
	j	.LBB4_215
.LBB4_70:
	s32i	a4, a1, 152
	bne	a10, a8, .LBB4_71
	j	.LBB4_216
.LBB4_71:
	float.s	f11, a15, 0
	ule.s	b0, f8, f11
	bf	b0, .LBB4_73
.LBB4_72:
	s32i	a15, a1, 152
.LBB4_73:
	lsi	f10, a1, 180
	lsi	f12, a1, 140
	add.s	f10, f10, f12
	lsi	f12, a1, 160
	ult.s	b0, f10, f12
	mov.n	a9, a5
	bt	b0, .LBB4_74
	j	.LBB4_217
.LBB4_74:
	lsi	f12, a1, 156
	ule.s	b0, f10, f12
	mov.n	a10, a4
	bf	b0, .LBB4_75
	j	.LBB4_218
.LBB4_75:
	un.s	b0, f10, f10
	mov.n	a12, a8
	bt	b0, .LBB4_76
	j	.LBB4_219
.LBB4_76:
	addi.n	a9, a12, 1
	mov.n	a10, a2
	blt	a9, a12, .LBB4_77
	j	.LBB4_220
.LBB4_77:
	s32i	a4, a1, 148
	bne	a10, a8, .LBB4_78
	j	.LBB4_221
.LBB4_78:
	float.s	f13, a12, 0
	ule.s	b0, f10, f13
	bf	b0, .LBB4_80
.LBB4_79:
	s32i	a12, a1, 148
.LBB4_80:
	lsi	f12, a1, 140
	add.s	f12, f8, f12
	lsi	f14, a1, 160
	ult.s	b0, f12, f14
	mov.n	a9, a5
	bt	b0, .LBB4_81
	j	.LBB4_222
.LBB4_81:
	lsi	f14, a1, 156
	ule.s	b0, f12, f14
	mov.n	a10, a4
	bf	b0, .LBB4_82
	j	.LBB4_223
.LBB4_82:
	un.s	b0, f12, f12
	mov.n	a14, a8
	bt	b0, .LBB4_83
	j	.LBB4_224
.LBB4_83:
	addi.n	a9, a14, 1
	mov.n	a10, a2
	blt	a9, a14, .LBB4_84
	j	.LBB4_225
.LBB4_84:
	s32i	a4, a1, 144
	bne	a10, a8, .LBB4_85
	j	.LBB4_226
.LBB4_85:
	float.s	f14, a14, 0
	ule.s	b0, f12, f14
	bf	b0, .LBB4_87
.LBB4_86:
	s32i	a14, a1, 144
.LBB4_87:
	lsi	f15, a1, 184
	lsi	f7, a1, 160
	ult.s	b0, f15, f7
	mov.n	a9, a5
	bt	b0, .LBB4_89
	lsi	f15, a1, 184
	trunc.s	a9, f15, 0
.LBB4_89:
	lsi	f15, a1, 184
	lsi	f7, a1, 156
	ule.s	b0, f15, f7
	mov.n	a10, a4
	bf	b0, .LBB4_90
	j	.LBB4_227
.LBB4_90:
	lsi	f15, a1, 184
	un.s	b0, f15, f15
	mov.n	a7, a8
	bt	b0, .LBB4_91
	j	.LBB4_228
.LBB4_91:
	addi.n	a9, a7, 1
	mov.n	a10, a2
	blt	a9, a7, .LBB4_92
	j	.LBB4_229
.LBB4_92:
	s32i	a4, a1, 132
	bne	a10, a8, .LBB4_93
	j	.LBB4_230
.LBB4_93:
	float.s	f7, a7, 0
	lsi	f15, a1, 184
	ule.s	b0, f15, f7
	bf	b0, .LBB4_95
.LBB4_94:
	s32i	a7, a1, 132
.LBB4_95:
	lsi	f15, a1, 184
	lsi	f6, a1, 176
	add.s	f15, f15, f6
	lsi	f6, a1, 160
	ult.s	b0, f15, f6
	mov.n	a9, a5
	bt	b0, .LBB4_96
	j	.LBB4_231
.LBB4_96:
	lsi	f6, a1, 156
	ule.s	b0, f15, f6
	mov.n	a11, a4
	bf	b0, .LBB4_97
	j	.LBB4_232
.LBB4_97:
	un.s	b0, f15, f15
	mov.n	a10, a8
	bt	b0, .LBB4_98
	j	.LBB4_233
.LBB4_98:
	addi.n	a9, a10, 1
	mov.n	a11, a2
	blt	a9, a10, .LBB4_99
	j	.LBB4_234
.LBB4_99:
	s32i	a4, a1, 128
	bne	a11, a8, .LBB4_100
	j	.LBB4_235
.LBB4_100:
	float.s	f5, a10, 0
	ule.s	b0, f15, f5
	bf	b0, .LBB4_102
.LBB4_101:
	s32i	a10, a1, 128
.LBB4_102:
	lsi	f6, a1, 184
	lsi	f4, a1, 164
	add.s	f6, f6, f4
	lsi	f4, a1, 160
	ult.s	b0, f6, f4
	mov.n	a9, a5
	bt	b0, .LBB4_103
	j	.LBB4_236
.LBB4_103:
	lsi	f4, a1, 156
	ule.s	b0, f6, f4
	mov.n	a11, a4
	bf	b0, .LBB4_104
	j	.LBB4_237
.LBB4_104:
	un.s	b0, f6, f6
	mov.n	a3, a8
	bt	b0, .LBB4_105
	j	.LBB4_238
.LBB4_105:
	addi.n	a9, a3, 1
	mov.n	a11, a2
	blt	a9, a3, .LBB4_106
	j	.LBB4_239
.LBB4_106:
	s32i	a4, a1, 124
	bne	a11, a8, .LBB4_107
	j	.LBB4_240
.LBB4_107:
	float.s	f3, a3, 0
	ule.s	b0, f6, f3
	bf	b0, .LBB4_109
.LBB4_108:
	s32i	a3, a1, 124
.LBB4_109:
	lsi	f4, a1, 164
	add.s	f4, f15, f4
	lsi	f2, a1, 160
	ult.s	b0, f4, f2
	mov.n	a9, a5
	bt	b0, .LBB4_110
	j	.LBB4_241
.LBB4_110:
	lsi	f2, a1, 156
	ule.s	b0, f4, f2
	mov.n	a11, a4
	bf	b0, .LBB4_111
	j	.LBB4_242
.LBB4_111:
	un.s	b0, f4, f4
	mov.n	a6, a8
	bt	b0, .LBB4_112
	j	.LBB4_243
.LBB4_112:
	addi.n	a9, a6, 1
	mov.n	a11, a2
	blt	a9, a6, .LBB4_113
	j	.LBB4_244
.LBB4_113:
	bne	a11, a8, .LBB4_114
	j	.LBB4_245
.LBB4_114:
	float.s	f2, a6, 0
	ule.s	b0, f4, f2
	bf	b0, .LBB4_115
	j	.LBB4_246
.LBB4_115:
	addi.n	a9, a13, -1
	mov.n	a11, a2
	blt	a9, a13, .LBB4_116
	j	.LBB4_247
.LBB4_116:
	xor	a11, a11, a2
	s32i	a5, a1, 136
	bne	a11, a8, .LBB4_117
	j	.LBB4_248
.LBB4_117:
	lsi	f1, a1, 180
	olt.s	b0, f1, f9
	bt	b0, .LBB4_118
	j	.LBB4_249
.LBB4_118:
	addi.n	a9, a15, -1
	mov.n	a13, a2
	blt	a9, a15, .LBB4_119
	j	.LBB4_250
.LBB4_119:
	xor	a11, a13, a2
	mov.n	a13, a5
	bne	a11, a8, .LBB4_120
	j	.LBB4_251
.LBB4_120:
	olt.s	b0, f8, f11
	bt	b0, .LBB4_121
	j	.LBB4_252
.LBB4_121:
	addi.n	a9, a12, -1
	mov.n	a15, a2
	blt	a9, a12, .LBB4_122
	j	.LBB4_253
.LBB4_122:
	xor	a11, a15, a2
	mov.n	a15, a5
	bne	a11, a8, .LBB4_123
	j	.LBB4_254
.LBB4_123:
	olt.s	b0, f10, f13
	bt	b0, .LBB4_124
	j	.LBB4_255
.LBB4_124:
	addi.n	a9, a14, -1
	mov.n	a12, a2
	blt	a9, a14, .LBB4_125
	j	.LBB4_256
.LBB4_125:
	xor	a11, a12, a2
	mov.n	a12, a5
	bne	a11, a8, .LBB4_126
	j	.LBB4_257
.LBB4_126:
	olt.s	b0, f12, f14
	bt	b0, .LBB4_127
	j	.LBB4_258
.LBB4_127:
	addi.n	a9, a7, -1
	mov.n	a14, a2
	blt	a9, a7, .LBB4_128
	j	.LBB4_259
.LBB4_128:
	xor	a11, a14, a2
	s32i	a5, a1, 120
	bne	a11, a8, .LBB4_129
	j	.LBB4_260
.LBB4_129:
	lsi	f8, a1, 184
	olt.s	b0, f8, f7
	bt	b0, .LBB4_130
	j	.LBB4_261
.LBB4_130:
	addi.n	a9, a10, -1
	mov.n	a14, a2
	blt	a9, a10, .LBB4_131
	j	.LBB4_262
.LBB4_131:
	xor	a11, a14, a2
	s32i	a5, a1, 116
	bne	a11, a8, .LBB4_132
	j	.LBB4_263
.LBB4_132:
	olt.s	b0, f15, f5
	bt	b0, .LBB4_133
	j	.LBB4_264
.LBB4_133:
	addi.n	a9, a3, -1
	mov.n	a10, a2
	blt	a9, a3, .LBB4_134
	j	.LBB4_265
.LBB4_134:
	xor	a10, a10, a2
	mov.n	a7, a5
	bne	a10, a8, .LBB4_136
.LBB4_135:
	mov.n	a7, a9
.LBB4_136:
	l32i	a9, a1, 168
	l32i	a10, a1, 152
	max	a9, a9, a10
	l32i	a10, a1, 136
	min	a11, a10, a13
	olt.s	b0, f6, f3
	bt	b0, .LBB4_138
	mov.n	a7, a3
.LBB4_138:
	l32i	a10, a1, 148
	max	a10, a9, a10
	min	a13, a11, a15
	addi.n	a9, a6, -1
	mov.n	a14, a2
	blt	a9, a6, .LBB4_140
	mov.n	a14, a8
.LBB4_140:
	l32i	a11, a1, 144
	max	a10, a10, a11
	movi	a11, 378
	min	a12, a13, a12
	movi	a13, 103
	xor	a14, a14, a2
	bne	a14, a8, .LBB4_142
	mov.n	a5, a9
.LBB4_142:
	min	a8, a10, a11
	s32i.n	a8, a1, 32
	max	a8, a12, a13
	s32i.n	a8, a1, 44
	olt.s	b0, f4, f2
	bt	b0, .LBB4_144
	mov.n	a5, a6
.LBB4_144:
	l32r	a10, .LCPI4_32
	l32r	a8, .LCPI4_33
	l32i	a11, a1, 196
	callx8	a8
	l32i.n	a8, a1, 32
	l32i.n	a9, a1, 44
	blt	a9, a8, .LBB4_145
	j	.LBB4_17
.LBB4_145:
	l32i	a8, a1, 132
	l32i	a9, a1, 128
	max	a8, a8, a9
	l32i	a9, a1, 124
	max	a8, a8, a9
	l32i	a9, a1, 120
	l32i	a11, a1, 116
	min	a9, a9, a11
	max	a8, a8, a4
	movi	a11, 385
	min	a9, a9, a7
	min	a11, a8, a11
	min	a8, a9, a5
	movi.n	a9, 80
	max	a8, a8, a9
	s32i	a11, a1, 88
	s32i.n	a8, a1, 20
	blt	a8, a11, .LBB4_146
	j	.LBB4_17
.LBB4_146:
	wfr	f8, a10
	ssi	f8, a1, 128
	movi	a9, 466
	l32i.n	a8, a1, 44
	s32i.n	a9, a1, 12
	mull	a9, a8, a9
	s32i.n	a9, a1, 24
	movi	a9, 932
	s32i.n	a9, a1, 8
	mull	a8, a8, a9
	l32i.n	a9, a1, 20
	addx2	a8, a9, a8
	l32i	a9, a1, 92
	add.n	a8, a9, a8
	s32i.n	a8, a1, 16
	l32r	a8, .LCPI4_34
	wfr	f8, a8
	ssi	f8, a1, 120
	l32r	a8, .LCPI4_32
	wfr	f8, a8
	ssi	f8, a1, 124
	l32r	a8, .LCPI4_35
	s32i.n	a8, a1, 28
	wfr	f8, a8
	ssi	f8, a1, 196
	l32r	a8, .LCPI4_36
	wfr	f8, a8
	ssi	f8, a1, 36
	l32r	a8, .LCPI4_37
	wfr	f8, a8
	ssi	f8, a1, 92
.LBB4_147:
	l32i.n	a8, a1, 44
	ufloat.s	f8, a8, 0
	lsi	f9, a1, 120
	add.s	f8, f8, f9
	lsi	f9, a1, 180
	sub.s	f8, f8, f9
	lsi	f9, a1, 176
	mul.s	f9, f9, f8
	ssi	f9, a1, 108
	lsi	f9, a1, 164
	mul.s	f8, f9, f8
	ssi	f8, a1, 40
	addi.n	a8, a8, 1
	s32i.n	a8, a1, 44
	l32i.n	a8, a1, 16
	s32i	a8, a1, 136
	l32i.n	a8, a1, 20
	s32i	a8, a1, 168
	j	.LBB4_150
.LBB4_148:
	l32i	a7, a1, 136
	l16ui	a10, a7, 0
	movi	a8, 1128
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi	a12, 255
	l32r	a8, .LCPI4_50
	callx8	a8
	s16i	a10, a7, 0
.LBB4_149:
	l32i	a9, a1, 168
	addi.n	a9, a9, 1
	l32i	a8, a1, 136
	addi.n	a8, a8, 2
	s32i	a8, a1, 136
	l32i	a8, a1, 88
	s32i	a9, a1, 168
	bne	a8, a9, .LBB4_150
	j	.LBB4_208
.LBB4_150:
	l32i	a8, a1, 168
	ufloat.s	f8, a8, 0
	lsi	f9, a1, 120
	add.s	f8, f8, f9
	lsi	f9, a1, 184
	sub.s	f8, f8, f9
	lsi	f9, a1, 172
	mul.s	f9, f9, f8
	lsi	f10, a1, 108
	sub.s	f9, f10, f9
	lsi	f10, a1, 128
	mul.s	f10, f10, f9
	lsi	f9, a1, 124
	ssi	f10, a1, 144
	olt.s	b0, f10, f9
	bf	b0, .LBB4_149
	lsi	f9, a1, 196
	lsi	f10, a1, 144
	ult.s	b0, f10, f9
	bt	b0, .LBB4_149
	lsi	f9, a1, 140
	mul.s	f8, f9, f8
	lsi	f9, a1, 40
	sub.s	f8, f8, f9
	lsi	f9, a1, 128
	mul.s	f9, f9, f8
	lsi	f8, a1, 196
	ssi	f9, a1, 132
	ult.s	b0, f9, f8
	bt	b0, .LBB4_149
	lsi	f8, a1, 124
	lsi	f9, a1, 132
	olt.s	b0, f9, f8
	bf	b0, .LBB4_149
	movi	a8, 720
	add.n	a8, a1, a8
	addi	a8, a8, 0
	s32i.n	a8, a1, 0
	lsi	f8, a1, 36
	lsi	f9, a1, 132
	mul.s	f8, f9, f8
	lsi	f9, a1, 92
	add.s	f9, f8, f9
	l32r	a6, .LCPI4_30
	lsi	f8, a1, 160
	ssi	f9, a1, 152
	ult.s	b0, f9, f8
	mov.n	a9, a6
	bt	b0, .LBB4_156
	lsi	f8, a1, 152
	trunc.s	a9, f8, 0
.LBB4_156:
	l32r	a8, .LCPI4_26
	lsi	f8, a1, 156
	lsi	f9, a1, 152
	ule.s	b0, f9, f8
	mov.n	a11, a8
	bf	b0, .LBB4_158
	mov.n	a11, a9
.LBB4_158:
	movi.n	a5, 0
	lsi	f8, a1, 152
	un.s	b0, f8, f8
	mov.n	a10, a5
	bt	b0, .LBB4_159
	j	.LBB4_181
.LBB4_159:
	addi.n	a11, a10, -1
	movi.n	a9, 1
	mov.n	a12, a9
	blt	a11, a10, .LBB4_160
	j	.LBB4_182
.LBB4_160:
	xor	a12, a12, a9
	mov.n	a3, a6
	bne	a12, a5, .LBB4_161
	j	.LBB4_183
.LBB4_161:
	float.s	f8, a10, 0
	lsi	f9, a1, 152
	olt.s	b0, f9, f8
	bt	b0, .LBB4_163
.LBB4_162:
	mov.n	a3, a10
.LBB4_163:
	l32r	a10, .LCPI4_38
	wfr	f8, a10
	lsi	f9, a1, 144
	mul.s	f8, f9, f8
	lsi	f9, a1, 92
	add.s	f9, f8, f9
	lsi	f8, a1, 160
	ssi	f9, a1, 148
	ult.s	b0, f9, f8
	mov.n	a10, a6
	bt	b0, .LBB4_164
	j	.LBB4_184
.LBB4_164:
	lsi	f8, a1, 156
	lsi	f9, a1, 148
	ule.s	b0, f9, f8
	bf	b0, .LBB4_165
	j	.LBB4_185
.LBB4_165:
	lsi	f8, a1, 148
	un.s	b0, f8, f8
	mov.n	a10, a5
	bt	b0, .LBB4_166
	j	.LBB4_186
.LBB4_166:
	addi.n	a8, a10, -1
	mov.n	a11, a9
	blt	a8, a10, .LBB4_167
	j	.LBB4_187
.LBB4_167:
	xor	a9, a11, a9
	bne	a9, a5, .LBB4_168
	j	.LBB4_188
.LBB4_168:
	float.s	f8, a10, 0
	lsi	f9, a1, 148
	olt.s	b0, f9, f8
	bt	b0, .LBB4_170
.LBB4_169:
	mov.n	a6, a10
.LBB4_170:
	max	a8, a3, a5
	movi	a9, 708
	s32i	a9, a1, 84
	min	a4, a8, a9
	max	a8, a6, a5
	movi.n	a9, 33
	s32i	a9, a1, 80
	min	a7, a8, a9
	movi	a8, 656
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi	a8, 200
	add.n	a8, a1, a8
	addi	a11, a8, 0
	l32r	a8, .LCPI4_39
	mov.n	a12, a4
	mov.n	a13, a7
	l32i	a14, a1, 96
	l32i	a15, a1, 100
	callx8	a8
	float.s	f8, a6, 0
	lsi	f9, a1, 148
	sub.s	f9, f9, f8
	l32r	a8, .LCPI4_40
	wfr	f8, a8
	mul.s	f9, f9, f8
	lsi	f10, a1, 196
	olt.s	b0, f9, f10
	bt	b0, .LBB4_171
	j	.LBB4_189
.LBB4_171:
	ule.s	b0, f10, f8
	mov.s	f9, f8
	bf	b0, .LBB4_172
	j	.LBB4_190
.LBB4_172:
	lsi	f10, a1, 196
	ult.s	b0, f9, f10
	mov.n	a8, a5
	bt	b0, .LBB4_174
.LBB4_173:
	utrunc.s	a8, f9, 0
.LBB4_174:
	l32r	a9, .LCPI4_41
	wfr	f10, a9
	movi.n	a9, -1
	ssi	f10, a1, 148
	ule.s	b0, f9, f10
	s32i	a9, a1, 116
	s32i	a9, a1, 112
	bf	b0, .LBB4_176
	s32i	a8, a1, 112
.LBB4_176:
	float.s	f9, a3, 0
	lsi	f10, a1, 152
	sub.s	f9, f10, f9
	mul.s	f10, f9, f8
	lsi	f9, a1, 196
	olt.s	b0, f10, f9
	bt	b0, .LBB4_177
	j	.LBB4_191
.LBB4_177:
	ule.s	b0, f9, f8
	bf	b0, .LBB4_178
	j	.LBB4_192
.LBB4_178:
	lsi	f9, a1, 196
	ult.s	b0, f8, f9
	bt	b0, .LBB4_179
	j	.LBB4_193
.LBB4_179:
	lsi	f9, a1, 148
	ule.s	b0, f8, f9
	bf	b0, .LBB4_180
	j	.LBB4_194
.LBB4_180:
	movi	a8, 656
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	beqz	a8, .LBB4_195
	j	.LBB4_266
.LBB4_181:
	mov.n	a10, a11
	addi.n	a11, a10, -1
	movi.n	a9, 1
	mov.n	a12, a9
	bge	a11, a10, .LBB4_182
	j	.LBB4_160
.LBB4_182:
	mov.n	a12, a5
	xor	a12, a12, a9
	mov.n	a3, a6
	beq	a12, a5, .LBB4_183
	j	.LBB4_161
.LBB4_183:
	mov.n	a3, a11
	float.s	f8, a10, 0
	lsi	f9, a1, 152
	olt.s	b0, f9, f8
	bt	b0, .LBB4_269
	j	.LBB4_162
.LBB4_269:
	j	.LBB4_163
.LBB4_184:
	lsi	f8, a1, 148
	trunc.s	a10, f8, 0
	lsi	f8, a1, 156
	lsi	f9, a1, 148
	ule.s	b0, f9, f8
	bt	b0, .LBB4_185
	j	.LBB4_165
.LBB4_185:
	mov.n	a8, a10
	lsi	f8, a1, 148
	un.s	b0, f8, f8
	mov.n	a10, a5
	bf	b0, .LBB4_186
	j	.LBB4_166
.LBB4_186:
	mov.n	a10, a8
	addi.n	a8, a10, -1
	mov.n	a11, a9
	bge	a8, a10, .LBB4_187
	j	.LBB4_167
.LBB4_187:
	mov.n	a11, a5
	xor	a9, a11, a9
	beq	a9, a5, .LBB4_188
	j	.LBB4_168
.LBB4_188:
	mov.n	a6, a8
	float.s	f8, a10, 0
	lsi	f9, a1, 148
	olt.s	b0, f9, f8
	bt	b0, .LBB4_270
	j	.LBB4_169
.LBB4_270:
	j	.LBB4_170
.LBB4_189:
	mov.s	f10, f9
	ule.s	b0, f10, f8
	mov.s	f9, f8
	bt	b0, .LBB4_190
	j	.LBB4_172
.LBB4_190:
	mov.s	f9, f10
	lsi	f10, a1, 196
	ult.s	b0, f9, f10
	mov.n	a8, a5
	bt	b0, .LBB4_271
	j	.LBB4_173
.LBB4_271:
	j	.LBB4_174
.LBB4_191:
	mov.s	f9, f10
	ule.s	b0, f9, f8
	bt	b0, .LBB4_192
	j	.LBB4_178
.LBB4_192:
	mov.s	f8, f9
	lsi	f9, a1, 196
	ult.s	b0, f8, f9
	bf	b0, .LBB4_193
	j	.LBB4_179
.LBB4_193:
	utrunc.s	a5, f8, 0
	lsi	f9, a1, 148
	ule.s	b0, f8, f9
	bt	b0, .LBB4_194
	j	.LBB4_180
.LBB4_194:
	s32i	a5, a1, 116
	movi	a8, 656
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	bnez	a8, .LBB4_266
.LBB4_195:
	l32i	a8, a1, 672
	s32i	a8, a1, 76
	l32i	a8, a1, 668
	s32i	a8, a1, 64
	l32i	a8, a1, 664
	s32i	a8, a1, 68
	l32i	a8, a1, 660
	s32i	a8, a1, 72
	movi	a8, 720
	add.n	a8, a1, a8
	addi	a8, a8, 0
	s32i.n	a8, a1, 0
	addi.n	a8, a3, 1
	movi.n	a9, 0
	s32i	a9, a1, 152
	max	a8, a8, a9
	l32i	a9, a1, 84
	min	a5, a8, a9
	movi	a8, 656
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi	a8, 200
	add.n	a8, a1, a8
	addi	a11, a8, 0
	l32r	a8, .LCPI4_42
	mov.n	a12, a5
	mov.n	a13, a7
	l32i	a14, a1, 96
	l32i	a15, a1, 100
	callx8	a8
	movi	a8, 656
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	bnez	a8, .LBB4_266
	l32i	a8, a1, 672
	s32i	a8, a1, 84
	l32i	a7, a1, 668
	l32i	a8, a1, 664
	s32i.n	a8, a1, 56
	l32i	a8, a1, 660
	s32i.n	a8, a1, 60
	movi	a8, 720
	add.n	a8, a1, a8
	addi	a8, a8, 0
	s32i.n	a8, a1, 0
	addi.n	a8, a6, 1
	l32i	a9, a1, 152
	max	a8, a8, a9
	l32i	a9, a1, 80
	min	a6, a8, a9
	movi	a8, 656
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi	a8, 200
	add.n	a8, a1, a8
	addi	a11, a8, 0
	l32r	a8, .LCPI4_43
	mov.n	a12, a4
	mov.n	a13, a6
	l32i	a14, a1, 96
	l32i	a15, a1, 100
	callx8	a8
	movi	a8, 656
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	bnez	a8, .LBB4_266
	l32i	a8, a1, 672
	s32i	a8, a1, 80
	l32i	a4, a1, 668
	l32i	a8, a1, 664
	s32i.n	a8, a1, 48
	l32i	a8, a1, 660
	s32i.n	a8, a1, 52
	movi	a8, 720
	add.n	a8, a1, a8
	addi	a8, a8, 0
	s32i.n	a8, a1, 0
	movi	a8, 656
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi	a8, 200
	add.n	a8, a1, a8
	addi	a11, a8, 0
	l32r	a8, .LCPI4_44
	mov.n	a12, a5
	mov.n	a13, a6
	l32i	a14, a1, 96
	l32i	a15, a1, 100
	callx8	a8
	movi	a8, 656
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	bnez	a8, .LBB4_266
	movi	a8, 256
	l32i	a11, a1, 116
	sub	a9, a8, a11
	l32i	a12, a1, 112
	sub	a8, a8, a12
	mull	a6, a8, a9
	l32i	a10, a1, 64
	mull	a10, a10, a6
	mull	a5, a8, a11
	mull	a8, a7, a5
	add.n	a8, a10, a8
	mull	a7, a9, a12
	mull	a9, a4, a7
	add.n	a8, a8, a9
	mull	a4, a12, a11
	l32i	a9, a1, 668
	mull	a9, a9, a4
	add.n	a8, a8, a9
	l32r	a3, .LCPI4_45
	add.n	a8, a8, a3
	extui	a8, a8, 16, 16
	movi	a9, 1136
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32i	a8, a1, 68
	mull	a8, a8, a6
	l32i.n	a9, a1, 56
	mull	a9, a9, a5
	add.n	a8, a8, a9
	l32i.n	a9, a1, 48
	mull	a9, a9, a7
	add.n	a8, a8, a9
	l32i	a9, a1, 664
	mull	a9, a9, a4
	add.n	a8, a8, a9
	add.n	a8, a8, a3
	extui	a8, a8, 16, 16
	movi	a9, 1132
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32i	a8, a1, 72
	mull	a8, a8, a6
	l32i.n	a9, a1, 60
	mull	a9, a9, a5
	add.n	a8, a8, a9
	l32i.n	a9, a1, 52
	mull	a9, a9, a7
	add.n	a8, a8, a9
	l32i	a9, a1, 660
	mull	a9, a9, a4
	add.n	a8, a8, a9
	add.n	a8, a8, a3
	extui	a8, a8, 16, 16
	movi	a9, 1128
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32i	a8, a1, 672
	s32i	a8, a1, 116
	lsi	f8, a1, 132
	rfr	a12, f8
	lsi	f8, a1, 144
	rfr	a13, f8
	l32r	a8, .LCPI4_46
	l32i	a10, a1, 192
	l32i	a11, a1, 188
	callx8	a8
	wfr	f8, a10
	l32i	a8, a1, 76
	mull	a8, a8, a6
	l32i	a9, a1, 84
	mull	a9, a9, a5
	add.n	a8, a8, a9
	l32i	a9, a1, 80
	mull	a9, a9, a7
	add.n	a8, a8, a9
	l32i	a9, a1, 116
	mull	a9, a9, a4
	add.n	a8, a8, a9
	add.n	a8, a8, a3
	extui	a8, a8, 16, 16
	ufloat.s	f9, a8, 0
	mul.s	f8, f8, f9
	lsi	f9, a1, 120
	add.s	f9, f8, f9
	l32i.n	a8, a1, 28
	wfr	f8, a8
	olt.s	b0, f9, f8
	mov.s	f10, f8
	bf	b0, .LBB4_205
	l32r	a8, .LCPI4_47
	wfr	f9, a8
	ule.s	b0, f10, f9
	bt	b0, .LBB4_206
.LBB4_200:
	ult.s	b0, f9, f8
	bf	b0, .LBB4_207
.LBB4_201:
	lsi	f8, a1, 148
	ule.s	b0, f9, f8
	bt	b0, .LBB4_203
.LBB4_202:
	movi.n	a8, -1
	s32i	a8, a1, 152
.LBB4_203:
	l32i	a8, a1, 152
	movi	a9, 1140
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	beqz	a8, .LBB4_149
	l32i.n	a8, a1, 24
	l32i	a9, a1, 168
	add.n	a10, a8, a9
	l32i	a8, a1, 104
	bgeu	a10, a8, .LBB4_272
	j	.LBB4_148
.LBB4_272:
	j	.LBB4_267
.LBB4_205:
	mov.s	f10, f9
	l32r	a8, .LCPI4_47
	wfr	f9, a8
	ule.s	b0, f10, f9
	bf	b0, .LBB4_200
.LBB4_206:
	mov.s	f9, f10
	ult.s	b0, f9, f8
	bt	b0, .LBB4_201
.LBB4_207:
	utrunc.s	a8, f9, 0
	s32i	a8, a1, 152
	lsi	f8, a1, 148
	ule.s	b0, f9, f8
	bf	b0, .LBB4_202
	j	.LBB4_203
.LBB4_208:
	l32i.n	a8, a1, 8
	l32i.n	a9, a1, 16
	add.n	a9, a9, a8
	s32i.n	a9, a1, 16
	l32i.n	a8, a1, 12
	l32i.n	a9, a1, 24
	add.n	a9, a9, a8
	s32i.n	a9, a1, 24
	l32i.n	a8, a1, 32
	l32i.n	a9, a1, 44
	beq	a9, a8, .LBB4_273
	j	.LBB4_147
.LBB4_273:
	j	.LBB4_17
.LBB4_209:
	mov.n	a13, a9
	addi.n	a9, a13, 1
	movi.n	a2, 1
	mov.n	a10, a2
	bge	a9, a13, .LBB4_210
	j	.LBB4_63
.LBB4_210:
	mov.n	a10, a8
	s32i	a4, a1, 168
	beq	a10, a8, .LBB4_211
	j	.LBB4_64
.LBB4_211:
	s32i	a9, a1, 168
	float.s	f9, a13, 0
	lsi	f8, a1, 180
	ule.s	b0, f8, f9
	bf	b0, .LBB4_274
	j	.LBB4_65
.LBB4_274:
	j	.LBB4_66
.LBB4_212:
	trunc.s	a9, f8, 0
	lsi	f10, a1, 156
	ule.s	b0, f8, f10
	mov.n	a10, a4
	bt	b0, .LBB4_213
	j	.LBB4_68
.LBB4_213:
	mov.n	a10, a9
	un.s	b0, f8, f8
	mov.n	a15, a8
	bf	b0, .LBB4_214
	j	.LBB4_69
.LBB4_214:
	mov.n	a15, a10
	addi.n	a9, a15, 1
	mov.n	a10, a2
	bge	a9, a15, .LBB4_215
	j	.LBB4_70
.LBB4_215:
	mov.n	a10, a8
	s32i	a4, a1, 152
	beq	a10, a8, .LBB4_216
	j	.LBB4_71
.LBB4_216:
	s32i	a9, a1, 152
	float.s	f11, a15, 0
	ule.s	b0, f8, f11
	bf	b0, .LBB4_275
	j	.LBB4_72
.LBB4_275:
	j	.LBB4_73
.LBB4_217:
	trunc.s	a9, f10, 0
	lsi	f12, a1, 156
	ule.s	b0, f10, f12
	mov.n	a10, a4
	bt	b0, .LBB4_218
	j	.LBB4_75
.LBB4_218:
	mov.n	a10, a9
	un.s	b0, f10, f10
	mov.n	a12, a8
	bf	b0, .LBB4_219
	j	.LBB4_76
.LBB4_219:
	mov.n	a12, a10
	addi.n	a9, a12, 1
	mov.n	a10, a2
	bge	a9, a12, .LBB4_220
	j	.LBB4_77
.LBB4_220:
	mov.n	a10, a8
	s32i	a4, a1, 148
	beq	a10, a8, .LBB4_221
	j	.LBB4_78
.LBB4_221:
	s32i	a9, a1, 148
	float.s	f13, a12, 0
	ule.s	b0, f10, f13
	bf	b0, .LBB4_276
	j	.LBB4_79
.LBB4_276:
	j	.LBB4_80
.LBB4_222:
	trunc.s	a9, f12, 0
	lsi	f14, a1, 156
	ule.s	b0, f12, f14
	mov.n	a10, a4
	bt	b0, .LBB4_223
	j	.LBB4_82
.LBB4_223:
	mov.n	a10, a9
	un.s	b0, f12, f12
	mov.n	a14, a8
	bf	b0, .LBB4_224
	j	.LBB4_83
.LBB4_224:
	mov.n	a14, a10
	addi.n	a9, a14, 1
	mov.n	a10, a2
	bge	a9, a14, .LBB4_225
	j	.LBB4_84
.LBB4_225:
	mov.n	a10, a8
	s32i	a4, a1, 144
	beq	a10, a8, .LBB4_226
	j	.LBB4_85
.LBB4_226:
	s32i	a9, a1, 144
	float.s	f14, a14, 0
	ule.s	b0, f12, f14
	bf	b0, .LBB4_277
	j	.LBB4_86
.LBB4_277:
	j	.LBB4_87
.LBB4_227:
	mov.n	a10, a9
	lsi	f15, a1, 184
	un.s	b0, f15, f15
	mov.n	a7, a8
	bf	b0, .LBB4_228
	j	.LBB4_91
.LBB4_228:
	mov.n	a7, a10
	addi.n	a9, a7, 1
	mov.n	a10, a2
	bge	a9, a7, .LBB4_229
	j	.LBB4_92
.LBB4_229:
	mov.n	a10, a8
	s32i	a4, a1, 132
	beq	a10, a8, .LBB4_230
	j	.LBB4_93
.LBB4_230:
	s32i	a9, a1, 132
	float.s	f7, a7, 0
	lsi	f15, a1, 184
	ule.s	b0, f15, f7
	bf	b0, .LBB4_278
	j	.LBB4_94
.LBB4_278:
	j	.LBB4_95
.LBB4_231:
	trunc.s	a9, f15, 0
	lsi	f6, a1, 156
	ule.s	b0, f15, f6
	mov.n	a11, a4
	bt	b0, .LBB4_232
	j	.LBB4_97
.LBB4_232:
	mov.n	a11, a9
	un.s	b0, f15, f15
	mov.n	a10, a8
	bf	b0, .LBB4_233
	j	.LBB4_98
.LBB4_233:
	mov.n	a10, a11
	addi.n	a9, a10, 1
	mov.n	a11, a2
	bge	a9, a10, .LBB4_234
	j	.LBB4_99
.LBB4_234:
	mov.n	a11, a8
	s32i	a4, a1, 128
	beq	a11, a8, .LBB4_235
	j	.LBB4_100
.LBB4_235:
	s32i	a9, a1, 128
	float.s	f5, a10, 0
	ule.s	b0, f15, f5
	bf	b0, .LBB4_279
	j	.LBB4_101
.LBB4_279:
	j	.LBB4_102
.LBB4_236:
	trunc.s	a9, f6, 0
	lsi	f4, a1, 156
	ule.s	b0, f6, f4
	mov.n	a11, a4
	bt	b0, .LBB4_237
	j	.LBB4_104
.LBB4_237:
	mov.n	a11, a9
	un.s	b0, f6, f6
	mov.n	a3, a8
	bf	b0, .LBB4_238
	j	.LBB4_105
.LBB4_238:
	mov.n	a3, a11
	addi.n	a9, a3, 1
	mov.n	a11, a2
	bge	a9, a3, .LBB4_239
	j	.LBB4_106
.LBB4_239:
	mov.n	a11, a8
	s32i	a4, a1, 124
	beq	a11, a8, .LBB4_240
	j	.LBB4_107
.LBB4_240:
	s32i	a9, a1, 124
	float.s	f3, a3, 0
	ule.s	b0, f6, f3
	bf	b0, .LBB4_280
	j	.LBB4_108
.LBB4_280:
	j	.LBB4_109
.LBB4_241:
	trunc.s	a9, f4, 0
	lsi	f2, a1, 156
	ule.s	b0, f4, f2
	mov.n	a11, a4
	bt	b0, .LBB4_242
	j	.LBB4_111
.LBB4_242:
	mov.n	a11, a9
	un.s	b0, f4, f4
	mov.n	a6, a8
	bf	b0, .LBB4_243
	j	.LBB4_112
.LBB4_243:
	mov.n	a6, a11
	addi.n	a9, a6, 1
	mov.n	a11, a2
	bge	a9, a6, .LBB4_244
	j	.LBB4_113
.LBB4_244:
	mov.n	a11, a8
	beq	a11, a8, .LBB4_245
	j	.LBB4_114
.LBB4_245:
	mov.n	a4, a9
	float.s	f2, a6, 0
	ule.s	b0, f4, f2
	bt	b0, .LBB4_246
	j	.LBB4_115
.LBB4_246:
	mov.n	a4, a6
	addi.n	a9, a13, -1
	mov.n	a11, a2
	bge	a9, a13, .LBB4_247
	j	.LBB4_116
.LBB4_247:
	mov.n	a11, a8
	xor	a11, a11, a2
	s32i	a5, a1, 136
	beq	a11, a8, .LBB4_248
	j	.LBB4_117
.LBB4_248:
	s32i	a9, a1, 136
	lsi	f1, a1, 180
	olt.s	b0, f1, f9
	bf	b0, .LBB4_249
	j	.LBB4_118
.LBB4_249:
	s32i	a13, a1, 136
	addi.n	a9, a15, -1
	mov.n	a13, a2
	bge	a9, a15, .LBB4_250
	j	.LBB4_119
.LBB4_250:
	mov.n	a13, a8
	xor	a11, a13, a2
	mov.n	a13, a5
	beq	a11, a8, .LBB4_251
	j	.LBB4_120
.LBB4_251:
	mov.n	a13, a9
	olt.s	b0, f8, f11
	bf	b0, .LBB4_252
	j	.LBB4_121
.LBB4_252:
	mov.n	a13, a15
	addi.n	a9, a12, -1
	mov.n	a15, a2
	bge	a9, a12, .LBB4_253
	j	.LBB4_122
.LBB4_253:
	mov.n	a15, a8
	xor	a11, a15, a2
	mov.n	a15, a5
	beq	a11, a8, .LBB4_254
	j	.LBB4_123
.LBB4_254:
	mov.n	a15, a9
	olt.s	b0, f10, f13
	bf	b0, .LBB4_255
	j	.LBB4_124
.LBB4_255:
	mov.n	a15, a12
	addi.n	a9, a14, -1
	mov.n	a12, a2
	bge	a9, a14, .LBB4_256
	j	.LBB4_125
.LBB4_256:
	mov.n	a12, a8
	xor	a11, a12, a2
	mov.n	a12, a5
	beq	a11, a8, .LBB4_257
	j	.LBB4_126
.LBB4_257:
	mov.n	a12, a9
	olt.s	b0, f12, f14
	bf	b0, .LBB4_258
	j	.LBB4_127
.LBB4_258:
	mov.n	a12, a14
	addi.n	a9, a7, -1
	mov.n	a14, a2
	bge	a9, a7, .LBB4_259
	j	.LBB4_128
.LBB4_259:
	mov.n	a14, a8
	xor	a11, a14, a2
	s32i	a5, a1, 120
	beq	a11, a8, .LBB4_260
	j	.LBB4_129
.LBB4_260:
	s32i	a9, a1, 120
	lsi	f8, a1, 184
	olt.s	b0, f8, f7
	bf	b0, .LBB4_261
	j	.LBB4_130
.LBB4_261:
	s32i	a7, a1, 120
	addi.n	a9, a10, -1
	mov.n	a14, a2
	bge	a9, a10, .LBB4_262
	j	.LBB4_131
.LBB4_262:
	mov.n	a14, a8
	xor	a11, a14, a2
	s32i	a5, a1, 116
	beq	a11, a8, .LBB4_263
	j	.LBB4_132
.LBB4_263:
	s32i	a9, a1, 116
	olt.s	b0, f15, f5
	bf	b0, .LBB4_264
	j	.LBB4_133
.LBB4_264:
	s32i	a10, a1, 116
	addi.n	a9, a3, -1
	mov.n	a10, a2
	bge	a9, a3, .LBB4_265
	j	.LBB4_134
.LBB4_265:
	mov.n	a10, a8
	xor	a10, a10, a2
	mov.n	a7, a5
	bne	a10, a8, .LBB4_281
	j	.LBB4_135
.LBB4_281:
	j	.LBB4_136
.LBB4_266:
	movi.n	a2, 0
	retw.n
.LBB4_267:
	l32r	a12, .LCPI4_48
	l32r	a8, .LCPI4_49
	l32i	a11, a1, 104
	callx8	a8
.Lfunc_end4:
	.size	wanted_line_draw, .Lfunc_end4-wanted_line_draw

	.literal_position
	.literal .LCPI5_0, _RNvMs_NtCs9Mx6SmzW0h0_12wanted_round17line_presentationNtB4_5Actor11request_end
	.section	.text.wanted_line_draw,"ax",@progbits
	.section	.text.wanted_line_end,"ax",@progbits
	.global	wanted_line_end
	.p2align	2
	.type	wanted_line_end,@function
wanted_line_end:
	entry	a1, 32
	mov.n	a10, a2
	l32r	a8, .LCPI5_0
	callx8	a8
	movi	a8, 255
	and	a9, a10, a8
	beq	a9, a8, .LBB5_2
	movi.n	a2, 0
	retw.n
.LBB5_2:
	movi.n	a2, 1
	retw.n
.Lfunc_end5:
	.size	wanted_line_end, .Lfunc_end5-wanted_line_end

	.literal_position
	.literal .LCPI6_0, _RNvMs_NtCs9Mx6SmzW0h0_12wanted_round17line_presentationNtB4_5Actor10initialize
	.section	.text.wanted_line_end,"ax",@progbits
	.section	.text.wanted_line_initialize,"ax",@progbits
	.global	wanted_line_initialize
	.p2align	2
	.type	wanted_line_initialize,@function
wanted_line_initialize:
	entry	a1, 48
	mov.n	a14, a5
	mov.n	a13, a4
	mov.n	a15, a3
	mov.n	a11, a2
	addi	a10, a1, 0
	movi.n	a2, 0
	l32r	a8, .LCPI6_0
	mov.n	a12, a2
	callx8	a8
	l8ui	a8, a1, 0
	bne	a8, a2, .LBB6_2
	movi.n	a2, 1
.LBB6_2:
	retw.n
.Lfunc_end6:
	.size	wanted_line_initialize, .Lfunc_end6-wanted_line_initialize

	.literal_position
	.literal .LCPI7_0, _RNvMs_NtCs9Mx6SmzW0h0_12wanted_round17line_presentationNtB4_5Actor10next_event
	.section	.text.wanted_line_initialize,"ax",@progbits
	.section	.text.wanted_line_next,"ax",@progbits
	.global	wanted_line_next
	.p2align	2
	.type	wanted_line_next,@function
wanted_line_next:
	entry	a1, 32
	mov.n	a10, a2
	l32r	a8, .LCPI7_0
	callx8	a8
	movi.n	a8, -1
	xor	a8, a10, a8
	movi.n	a9, 1
	and	a2, a8, a9
	retw.n
.Lfunc_end7:
	.size	wanted_line_next, .Lfunc_end7-wanted_line_next

	.type	.Lanon.b2cac200eda99044ed7a149f15fa8ce5.0,@object
	.section	.rodata.str1.1,"aMS",@progbits,1
.Lanon.b2cac200eda99044ed7a149f15fa8ce5.0:
	.asciz	"/Users/xyz/Documents/Codex/2026-11-26/i-want-to-make-a-simulator/outputs/wanted-round/src/win_assets.rs"
	.size	.Lanon.b2cac200eda99044ed7a149f15fa8ce5.0, 104

	.type	.Lanon.b2cac200eda99044ed7a149f15fa8ce5.1,@object
	.section	.rodata..Lanon.b2cac200eda99044ed7a149f15fa8ce5.1,"a",@progbits
	.p2align	2, 0x0
.Lanon.b2cac200eda99044ed7a149f15fa8ce5.1:
	.word	.Lanon.b2cac200eda99044ed7a149f15fa8ce5.0
	.asciz	"g\000\000\000\341\000\000\000\r\000\000"
	.size	.Lanon.b2cac200eda99044ed7a149f15fa8ce5.1, 16

	.type	.Lanon.b2cac200eda99044ed7a149f15fa8ce5.2,@object
	.section	.rodata..Lanon.b2cac200eda99044ed7a149f15fa8ce5.2,"a",@progbits
	.p2align	2, 0x0
.Lanon.b2cac200eda99044ed7a149f15fa8ce5.2:
	.word	.Lanon.b2cac200eda99044ed7a149f15fa8ce5.0
	.asciz	"g\000\000\000\342\000\000\000\032\000\000"
	.size	.Lanon.b2cac200eda99044ed7a149f15fa8ce5.2, 16

	.type	.Lanon.b2cac200eda99044ed7a149f15fa8ce5.3,@object
	.section	.rodata..Lanon.b2cac200eda99044ed7a149f15fa8ce5.3,"a",@progbits
	.p2align	2, 0x0
.Lanon.b2cac200eda99044ed7a149f15fa8ce5.3:
	.word	.Lanon.b2cac200eda99044ed7a149f15fa8ce5.0
	.asciz	"g\000\000\000\345\000\000\000;\000\000"
	.size	.Lanon.b2cac200eda99044ed7a149f15fa8ce5.3, 16

	.type	.Lanon.b2cac200eda99044ed7a149f15fa8ce5.4,@object
	.section	.rodata..Lanon.b2cac200eda99044ed7a149f15fa8ce5.4,"a",@progbits
	.p2align	2, 0x0
.Lanon.b2cac200eda99044ed7a149f15fa8ce5.4:
	.word	.Lanon.b2cac200eda99044ed7a149f15fa8ce5.0
	.asciz	"g\000\000\000\345\000\000\000\037\000\000"
	.size	.Lanon.b2cac200eda99044ed7a149f15fa8ce5.4, 16

	.type	.Lanon.b2cac200eda99044ed7a149f15fa8ce5.5,@object
	.section	.rodata..Lanon.b2cac200eda99044ed7a149f15fa8ce5.5,"a",@progbits
	.p2align	2, 0x0
.Lanon.b2cac200eda99044ed7a149f15fa8ce5.5:
	.word	.Lanon.b2cac200eda99044ed7a149f15fa8ce5.0
	.asciz	"g\000\000\000\335\000\000\000D\000\000"
	.size	.Lanon.b2cac200eda99044ed7a149f15fa8ce5.5, 16

	.type	.Lanon.b2cac200eda99044ed7a149f15fa8ce5.6,@object
	.section	.rodata..Lanon.b2cac200eda99044ed7a149f15fa8ce5.6,"a",@progbits
	.p2align	2, 0x0
.Lanon.b2cac200eda99044ed7a149f15fa8ce5.6:
	.word	.Lanon.b2cac200eda99044ed7a149f15fa8ce5.0
	.asciz	"g\000\000\000\325\000\000\0002\000\000"
	.size	.Lanon.b2cac200eda99044ed7a149f15fa8ce5.6, 16

	.type	.Lanon.b2cac200eda99044ed7a149f15fa8ce5.7,@object
	.section	.rodata..Lanon.b2cac200eda99044ed7a149f15fa8ce5.7,"a",@progbits
	.p2align	2, 0x0
.Lanon.b2cac200eda99044ed7a149f15fa8ce5.7:
	.word	.Lanon.b2cac200eda99044ed7a149f15fa8ce5.0
	.asciz	"g\000\000\000o\001\000\000(\000\000"
	.size	.Lanon.b2cac200eda99044ed7a149f15fa8ce5.7, 16

	.ident	"rustc version 1.97.0-nightly (8ea53bcd7 2026-07-08) (1.97.0.0)"
	.section	".note.GNU-stack","",@progbits
