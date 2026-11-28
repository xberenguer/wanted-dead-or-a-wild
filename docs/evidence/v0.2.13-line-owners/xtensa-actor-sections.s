	.literal .LCPI99_0, .Lanon.666d57d7a9e5414bb3373626d290350f.155
	.literal .LCPI99_1, _RNvNtNtCsl0oeNk2RCTH_4core5slice5index16slice_index_fail
	.literal .LCPI99_2, memmove
	.literal .LCPI99_3, .Lanon.666d57d7a9e5414bb3373626d290350f.163
	.literal .LCPI99_4, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.section	.text._RNvMs1_NtCsjJ35ykBksse_12wanted_round7win_runNtB5_3Run9next_step,"ax",@progbits
	.section	.text._RNvMs1_NtNtCsjJ35ykBksse_12wanted_round17line_presentation6engineNtB5_6Shader11next_cancel,"ax",@progbits
	.p2align	2
	.type	_RNvMs1_NtNtCsjJ35ykBksse_12wanted_round17line_presentation6engineNtB5_6Shader11next_cancel,@function
_RNvMs1_NtNtCsjJ35ykBksse_12wanted_round17line_presentation6engineNtB5_6Shader11next_cancel:
	entry	a1, 112
	s32i.n	a2, a1, 52
	l8ui	a8, a4, 73
	l8ui	a11, a4, 72
	movi	a9, 255
	bltu	a8, a11, .LBB99_1
	j	.LBB99_23
.LBB99_1:
	movi.n	a10, 17
	maxu	a10, a8, a10
	addx4	a12, a8, a4
	addi.n	a12, a12, 4
	l32i	a13, a3, 264
	s32i.n	a13, a1, 4
	l32i	a13, a3, 248
	s32i.n	a13, a1, 8
	l32i	a13, a3, 232
	s32i.n	a13, a1, 12
	l32i	a13, a3, 216
	s32i.n	a13, a1, 16
	l32i	a13, a3, 200
	s32i.n	a13, a1, 20
	l32i	a13, a3, 184
	s32i.n	a13, a1, 24
	l32i	a13, a3, 168
	s32i.n	a13, a1, 28
	l32i	a13, a3, 152
	s32i.n	a13, a1, 32
	l32i	a13, a3, 136
	s32i.n	a13, a1, 36
	l32i	a13, a3, 120
	s32i.n	a13, a1, 40
	l32i	a13, a3, 104
	s32i.n	a13, a1, 44
	l32i	a13, a3, 88
	s32i.n	a13, a1, 48
	l32i	a13, a3, 72
	l32i.n	a2, a3, 56
	l32i.n	a14, a3, 40
	l32i.n	a15, a3, 24
	l32i.n	a7, a3, 8
	j	.LBB99_3
.LBB99_2:
	and	a6, a8, a9
	addi.n	a12, a12, 4
	beq	a11, a6, .LBB99_23
.LBB99_3:
	bne	a10, a8, .LBB99_4
	j	.LBB99_48
.LBB99_4:
	l32i.n	a6, a12, 0
	addi.n	a8, a8, 1
	s8i	a8, a4, 73
	beqz	a6, .LBB99_2
	beq	a7, a6, .LBB99_24
	beq	a15, a6, .LBB99_25
	beq	a14, a6, .LBB99_26
	beq	a2, a6, .LBB99_27
	beq	a13, a6, .LBB99_28
	l32i.n	a5, a1, 48
	beq	a5, a6, .LBB99_29
	l32i.n	a5, a1, 44
	beq	a5, a6, .LBB99_30
	l32i.n	a5, a1, 40
	beq	a5, a6, .LBB99_31
	l32i.n	a5, a1, 36
	beq	a5, a6, .LBB99_32
	l32i.n	a5, a1, 32
	beq	a5, a6, .LBB99_33
	l32i.n	a5, a1, 28
	beq	a5, a6, .LBB99_34
	l32i.n	a5, a1, 24
	beq	a5, a6, .LBB99_35
	l32i.n	a5, a1, 20
	beq	a5, a6, .LBB99_36
	l32i.n	a5, a1, 16
	beq	a5, a6, .LBB99_37
	l32i.n	a5, a1, 12
	beq	a5, a6, .LBB99_38
	l32i.n	a5, a1, 8
	beq	a5, a6, .LBB99_39
	l32i.n	a5, a1, 4
	bne	a5, a6, .LBB99_2
	movi.n	a8, 16
	j	.LBB99_40
.LBB99_23:
	l32i.n	a8, a1, 52
	s8i	a9, a8, 14
	retw.n
.LBB99_24:
	movi.n	a8, 0
	j	.LBB99_40
.LBB99_25:
	movi.n	a8, 1
	j	.LBB99_40
.LBB99_26:
	movi.n	a8, 2
	j	.LBB99_40
.LBB99_27:
	movi.n	a8, 3
	j	.LBB99_40
.LBB99_28:
	movi.n	a8, 4
	j	.LBB99_40
.LBB99_29:
	movi.n	a8, 5
	j	.LBB99_40
.LBB99_30:
	movi.n	a8, 6
	j	.LBB99_40
.LBB99_31:
	movi.n	a8, 7
	j	.LBB99_40
.LBB99_32:
	movi.n	a8, 8
	j	.LBB99_40
.LBB99_33:
	movi.n	a8, 9
	j	.LBB99_40
.LBB99_34:
	movi.n	a8, 10
	j	.LBB99_40
.LBB99_35:
	movi.n	a8, 11
	j	.LBB99_40
.LBB99_36:
	movi.n	a8, 12
	j	.LBB99_40
.LBB99_37:
	movi.n	a8, 13
	j	.LBB99_40
.LBB99_38:
	movi.n	a8, 14
	j	.LBB99_40
.LBB99_39:
	movi.n	a8, 15
.LBB99_40:
	_slli	a9, a8, 4
	add.n	a7, a3, a9
	l32i.n	a9, a7, 12
	s32i	a9, a1, 68
	l32i.n	a9, a7, 8
	s32i	a9, a1, 64
	l32i.n	a9, a7, 4
	s32i.n	a9, a1, 60
	l32i.n	a9, a7, 0
	s32i.n	a9, a1, 56
	movi	a9, 339
	add.n	a6, a3, a9
	l8ui	a11, a6, 0
	movi.n	a9, 18
	bgeu	a11, a9, .LBB99_47
	beqz	a11, .LBB99_46
	movi.n	a9, 0
	movi	a12, 322
.LBB99_43:
	add.n	a13, a3, a9
	add.n	a10, a13, a12
	l8ui	a14, a10, 0
	beq	a14, a8, .LBB99_45
	addi.n	a9, a9, 1
	bne	a11, a9, .LBB99_43
	j	.LBB99_46
.LBB99_45:
	movi	a8, 323
	add.n	a8, a13, a8
	movi.n	a12, -1
	xor	a9, a9, a12
	add.n	a12, a9, a11
	l32r	a9, .LCPI99_2
	mov.n	a11, a8
	callx8	a9
	l8ui	a8, a6, 0
	addi.n	a8, a8, -1
	s8i	a8, a6, 0
.LBB99_46:
	movi.n	a8, 0
	s32i.n	a8, a7, 8
	s32i.n	a8, a7, 0
	s32i.n	a8, a7, 12
	s32i.n	a8, a7, 4
	l32i.n	a8, a1, 56
	l32i.n	a9, a1, 52
	s32i.n	a8, a9, 0
	l32i.n	a8, a1, 60
	s32i.n	a8, a9, 4
	l32i	a8, a1, 64
	s32i.n	a8, a9, 8
	l32i	a8, a1, 68
	s32i.n	a8, a9, 12
	retw.n
.LBB99_47:
	movi.n	a10, 0
	movi.n	a12, 17
	l32r	a13, .LCPI99_0
	l32r	a8, .LCPI99_1
	callx8	a8
.LBB99_48:
	movi.n	a11, 17
	l32r	a12, .LCPI99_3
	l32r	a8, .LCPI99_4
	callx8	a8
.Lfunc_end99:
	.size	_RNvMs1_NtNtCsjJ35ykBksse_12wanted_round17line_presentation6engineNtB5_6Shader11next_cancel, .Lfunc_end99-_RNvMs1_NtNtCsjJ35ykBksse_12wanted_round17line_presentation6engineNtB5_6Shader11next_cancel

	.literal_position
	.literal .LCPI100_0, .Lanon.666d57d7a9e5414bb3373626d290350f.164
	.literal .LCPI100_1, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.section	.text._RNvMs1_NtNtCsjJ35ykBksse_12wanted_round17line_presentation6engineNtB5_6Shader11next_cancel,"ax",@progbits
	.section	.text._RNvMs1_NtNtCsjJ35ykBksse_12wanted_round17line_presentation6engineNtB5_6Shader14finish_prepare,"ax",@progbits
	.p2align	2
	.type	_RNvMs1_NtNtCsjJ35ykBksse_12wanted_round17line_presentation6engineNtB5_6Shader14finish_prepare,@function
_RNvMs1_NtNtCsjJ35ykBksse_12wanted_round17line_presentation6engineNtB5_6Shader14finish_prepare:
	entry	a1, 32
	mov.n	a8, a2
	movi.n	a2, 1
	beqz	a3, .LBB100_37
	l32i.n	a10, a8, 8
	movi.n	a9, 0
	mov.n	a11, a9
	bne	a10, a3, .LBB100_2
	j	.LBB100_34
.LBB100_2:
	l32i.n	a10, a8, 24
	bne	a10, a3, .LBB100_4
	movi.n	a11, 1
	j	.LBB100_34
.LBB100_4:
	l32i.n	a10, a8, 40
	bne	a10, a3, .LBB100_6
	movi.n	a11, 2
	j	.LBB100_34
.LBB100_6:
	l32i.n	a10, a8, 56
	bne	a10, a3, .LBB100_8
	movi.n	a11, 3
	j	.LBB100_34
.LBB100_8:
	l32i	a10, a8, 72
	bne	a10, a3, .LBB100_10
	movi.n	a11, 4
	j	.LBB100_34
.LBB100_10:
	l32i	a10, a8, 88
	bne	a10, a3, .LBB100_12
	movi.n	a11, 5
	j	.LBB100_34
.LBB100_12:
	l32i	a10, a8, 104
	bne	a10, a3, .LBB100_14
	movi.n	a11, 6
	j	.LBB100_34
.LBB100_14:
	l32i	a10, a8, 120
	bne	a10, a3, .LBB100_16
	movi.n	a11, 7
	j	.LBB100_34
.LBB100_16:
	l32i	a10, a8, 136
	bne	a10, a3, .LBB100_18
	movi.n	a11, 8
	j	.LBB100_34
.LBB100_18:
	l32i	a10, a8, 152
	bne	a10, a3, .LBB100_20
	movi.n	a11, 9
	j	.LBB100_34
.LBB100_20:
	l32i	a10, a8, 168
	bne	a10, a3, .LBB100_22
	movi.n	a11, 10
	j	.LBB100_34
.LBB100_22:
	l32i	a10, a8, 184
	bne	a10, a3, .LBB100_24
	movi.n	a11, 11
	j	.LBB100_34
.LBB100_24:
	l32i	a10, a8, 200
	bne	a10, a3, .LBB100_26
	movi.n	a11, 12
	j	.LBB100_34
.LBB100_26:
	l32i	a10, a8, 216
	bne	a10, a3, .LBB100_28
	movi.n	a11, 13
	j	.LBB100_34
.LBB100_28:
	l32i	a10, a8, 232
	bne	a10, a3, .LBB100_30
	movi.n	a11, 14
	j	.LBB100_34
.LBB100_30:
	l32i	a10, a8, 248
	bne	a10, a3, .LBB100_32
	movi.n	a11, 15
	j	.LBB100_34
.LBB100_32:
	l32i	a10, a8, 264
	bne	a10, a3, .LBB100_37
	movi.n	a11, 16
.LBB100_34:
	_slli	a10, a11, 4
	add.n	a10, a8, a10
	s32i.n	a9, a10, 4
	s32i.n	a9, a10, 0
	movi	a9, 339
	add.n	a9, a8, a9
	l8ui	a10, a9, 0
	movi.n	a12, 17
	beq	a10, a12, .LBB100_37
	movi.n	a12, 16
	bltu	a12, a10, .LBB100_38
	movi	a12, 322
	add.n	a8, a8, a12
	add.n	a8, a8, a10
	s8i	a11, a8, 0
	l8ui	a8, a9, 0
	addi.n	a8, a8, 1
	s8i	a8, a9, 0
	movi.n	a2, 0
.LBB100_37:
	retw.n
.LBB100_38:
	movi.n	a11, 17
	l32r	a12, .LCPI100_0
	l32r	a8, .LCPI100_1
	callx8	a8
.Lfunc_end100:
	.size	_RNvMs1_NtNtCsjJ35ykBksse_12wanted_round17line_presentation6engineNtB5_6Shader14finish_prepare, .Lfunc_end100-_RNvMs1_NtNtCsjJ35ykBksse_12wanted_round17line_presentation6engineNtB5_6Shader14finish_prepare

	.section	.text._RNvMs1_NtNtCsjJ35ykBksse_12wanted_round17line_presentation6engineNtB5_6Shader3add,"ax",@progbits
	.p2align	2
	.type	_RNvMs1_NtNtCsjJ35ykBksse_12wanted_round17line_presentation6engineNtB5_6Shader3add,@function
_RNvMs1_NtNtCsjJ35ykBksse_12wanted_round17line_presentation6engineNtB5_6Shader3add:
	entry	a1, 80
	movi.n	a8, 1
	beqz	a3, .LBB101_18
	l32i.n	a9, a2, 8
	beq	a9, a3, .LBB101_18
	l32i.n	a10, a2, 24
	beq	a10, a3, .LBB101_18
	l32i.n	a11, a2, 40
	beq	a11, a3, .LBB101_18
	l32i.n	a12, a2, 56
	beq	a12, a3, .LBB101_18
	l32i	a13, a2, 72
	beq	a13, a3, .LBB101_18
	l32i	a14, a2, 88
	beq	a14, a3, .LBB101_18
	l32i	a15, a2, 104
	beq	a15, a3, .LBB101_18
	s32i.n	a15, a1, 36
	l32i	a15, a2, 120
	s32i.n	a15, a1, 32
	beq	a15, a3, .LBB101_18
	l32i	a15, a2, 136
	beq	a15, a3, .LBB101_18
	s32i.n	a15, a1, 28
	l32i	a15, a2, 152
	s32i.n	a15, a1, 24
	beq	a15, a3, .LBB101_18
	l32i	a15, a2, 168
	beq	a15, a3, .LBB101_18
	s32i.n	a15, a1, 20
	l32i	a15, a2, 184
	s32i.n	a15, a1, 16
	beq	a15, a3, .LBB101_18
	l32i	a15, a2, 200
	s32i.n	a15, a1, 12
	beq	a15, a3, .LBB101_18
	l32i	a15, a2, 216
	s32i.n	a15, a1, 8
	beq	a15, a3, .LBB101_18
	l32i	a15, a2, 232
	s32i.n	a15, a1, 4
	beq	a15, a3, .LBB101_18
	l32i	a15, a2, 248
	s32i.n	a15, a1, 0
	beq	a15, a3, .LBB101_18
	l32i	a15, a2, 264
	bne	a15, a3, .LBB101_19
.LBB101_18:
	mov.n	a2, a8
	retw.n
.LBB101_19:
	movi.n	a8, 2
	beqz	a9, .LBB101_37
	beqz	a10, .LBB101_38
	mov.n	a9, a8
	beqz	a11, .LBB101_53
	beqz	a12, .LBB101_39
	beqz	a13, .LBB101_40
	beqz	a14, .LBB101_41
	l32i.n	a9, a1, 36
	beqz	a9, .LBB101_42
	l32i.n	a9, a1, 32
	beqz	a9, .LBB101_43
	l32i.n	a9, a1, 28
	beqz	a9, .LBB101_44
	l32i.n	a9, a1, 24
	beqz	a9, .LBB101_45
	l32i.n	a9, a1, 20
	beqz	a9, .LBB101_46
	l32i.n	a9, a1, 16
	beqz	a9, .LBB101_47
	l32i.n	a9, a1, 12
	beqz	a9, .LBB101_48
	l32i.n	a9, a1, 8
	beqz	a9, .LBB101_49
	l32i.n	a9, a1, 4
	beqz	a9, .LBB101_50
	l32i.n	a9, a1, 0
	beqz	a9, .LBB101_51
	beqz	a15, .LBB101_52
	movi.n	a8, 1
	mov.n	a2, a8
	retw.n
.LBB101_37:
	movi.n	a9, 0
	j	.LBB101_53
.LBB101_38:
	movi.n	a9, 1
	j	.LBB101_53
.LBB101_39:
	movi.n	a9, 3
	j	.LBB101_53
.LBB101_40:
	movi.n	a9, 4
	j	.LBB101_53
.LBB101_41:
	movi.n	a9, 5
	j	.LBB101_53
.LBB101_42:
	movi.n	a9, 6
	j	.LBB101_53
.LBB101_43:
	movi.n	a9, 7
	j	.LBB101_53
.LBB101_44:
	movi.n	a9, 8
	j	.LBB101_53
.LBB101_45:
	movi.n	a9, 9
	j	.LBB101_53
.LBB101_46:
	movi.n	a9, 10
	j	.LBB101_53
.LBB101_47:
	movi.n	a9, 11
	j	.LBB101_53
.LBB101_48:
	movi.n	a9, 12
	j	.LBB101_53
.LBB101_49:
	movi.n	a9, 13
	j	.LBB101_53
.LBB101_50:
	movi.n	a9, 14
	j	.LBB101_53
.LBB101_51:
	movi.n	a9, 15
	j	.LBB101_53
.LBB101_52:
	movi.n	a9, 16
.LBB101_53:
	_slli	a9, a9, 4
	add.n	a9, a2, a9
	s32i.n	a7, a9, 4
	s32i.n	a6, a9, 0
	s8i	a4, a9, 14
	movi	a10, 255
	and	a11, a4, a10
	movi.n	a10, 1
	beq	a11, a10, .LBB101_55
	mov.n	a8, a10
.LBB101_55:
	s8i	a8, a9, 13
	s8i	a5, a9, 12
	s32i.n	a3, a9, 8
	movi.n	a8, 0
	mov.n	a2, a8
	retw.n
.Lfunc_end101:
	.size	_RNvMs1_NtNtCsjJ35ykBksse_12wanted_round17line_presentation6engineNtB5_6Shader3add, .Lfunc_end101-_RNvMs1_NtNtCsjJ35ykBksse_12wanted_round17line_presentation6engineNtB5_6Shader3add

	.literal_position
	.literal .LCPI102_0, memset
	.literal .LCPI102_1, .Lanon.666d57d7a9e5414bb3373626d290350f.166
	.literal .LCPI102_2, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI102_3, .Lanon.666d57d7a9e5414bb3373626d290350f.167
	.literal .LCPI102_4, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI102_5, .Lanon.666d57d7a9e5414bb3373626d290350f.165
	.literal .LCPI102_6, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI102_7, memcpy
	.section	.text._RNvMs1_NtNtCsjJ35ykBksse_12wanted_round17line_presentation6engineNtB5_6Shader3add,"ax",@progbits
	.section	.text._RNvMs1_NtNtCsjJ35ykBksse_12wanted_round17line_presentation6engineNtB5_6Shader7prepare,"ax",@progbits
	.p2align	2
	.type	_RNvMs1_NtNtCsjJ35ykBksse_12wanted_round17line_presentation6engineNtB5_6Shader7prepare,@function
_RNvMs1_NtNtCsjJ35ykBksse_12wanted_round17line_presentation6engineNtB5_6Shader7prepare:
	entry	a1, 112
	movi.n	a8, 1
	beqz	a4, .LBB102_48
	s32i.n	a8, a1, 0
	l32i.n	a9, a3, 8
	movi.n	a7, 0
	mov.n	a8, a7
	bne	a9, a4, .LBB102_2
	j	.LBB102_34
.LBB102_2:
	l32i.n	a8, a3, 24
	bne	a8, a4, .LBB102_4
	movi.n	a8, 1
	j	.LBB102_34
.LBB102_4:
	l32i.n	a8, a3, 40
	bne	a8, a4, .LBB102_6
	movi.n	a8, 2
	j	.LBB102_34
.LBB102_6:
	l32i.n	a8, a3, 56
	bne	a8, a4, .LBB102_8
	movi.n	a8, 3
	j	.LBB102_34
.LBB102_8:
	l32i	a8, a3, 72
	bne	a8, a4, .LBB102_10
	movi.n	a8, 4
	j	.LBB102_34
.LBB102_10:
	l32i	a8, a3, 88
	bne	a8, a4, .LBB102_12
	movi.n	a8, 5
	j	.LBB102_34
.LBB102_12:
	l32i	a8, a3, 104
	bne	a8, a4, .LBB102_14
	movi.n	a8, 6
	j	.LBB102_34
.LBB102_14:
	l32i	a8, a3, 120
	bne	a8, a4, .LBB102_16
	movi.n	a8, 7
	j	.LBB102_34
.LBB102_16:
	l32i	a8, a3, 136
	bne	a8, a4, .LBB102_18
	movi.n	a8, 8
	j	.LBB102_34
.LBB102_18:
	l32i	a8, a3, 152
	bne	a8, a4, .LBB102_20
	movi.n	a8, 9
	j	.LBB102_34
.LBB102_20:
	l32i	a8, a3, 168
	bne	a8, a4, .LBB102_22
	movi.n	a8, 10
	j	.LBB102_34
.LBB102_22:
	l32i	a8, a3, 184
	bne	a8, a4, .LBB102_24
	movi.n	a8, 11
	j	.LBB102_34
.LBB102_24:
	l32i	a8, a3, 200
	bne	a8, a4, .LBB102_26
	movi.n	a8, 12
	j	.LBB102_34
.LBB102_26:
	l32i	a8, a3, 216
	bne	a8, a4, .LBB102_28
	movi.n	a8, 13
	j	.LBB102_34
.LBB102_28:
	l32i	a8, a3, 232
	bne	a8, a4, .LBB102_30
	movi.n	a8, 14
	j	.LBB102_34
.LBB102_30:
	l32i	a8, a3, 248
	bne	a8, a4, .LBB102_32
	movi.n	a8, 15
	j	.LBB102_34
.LBB102_32:
	l32i	a8, a3, 264
	beq	a8, a4, .LBB102_33
	j	.LBB102_47
.LBB102_33:
	movi.n	a8, 16
.LBB102_34:
	_slli	a8, a8, 4
	add.n	a8, a3, a8
	l8ui	a5, a8, 13
	addi	a8, a1, 4
	addi.n	a6, a8, 4
	movi.n	a12, 68
	l32r	a8, .LCPI102_0
	mov.n	a10, a6
	mov.n	a11, a7
	callx8	a8
	s16i	a7, a1, 76
	s32i.n	a4, a1, 4
	movi	a8, 339
	add.n	a8, a3, a8
	l8ui	a8, a8, 0
	beqz	a8, .LBB102_43
	movi	a9, 322
	add.n	a9, a3, a9
	movi.n	a10, -1
	xor	a11, a5, a10
	movi.n	a14, 0
	movi.n	a12, 17
	mov.n	a13, a14
	j	.LBB102_37
.LBB102_36:
	addi.n	a13, a13, 1
	beq	a8, a13, .LBB102_43
.LBB102_37:
	beq	a13, a12, .LBB102_46
	add.n	a10, a9, a13
	l8ui	a10, a10, 0
	bgeu	a10, a12, .LBB102_45
	_slli	a10, a10, 4
	add.n	a10, a3, a10
	l32i.n	a15, a10, 8
	beqz	a15, .LBB102_44
	l8ui	a7, a10, 13
	and	a7, a7, a11
	s8i	a7, a10, 13
	movi	a10, 255
	and	a7, a7, a10
	bnez	a7, .LBB102_36
	and	a10, a14, a10
	movi.n	a14, 16
	bltu	a14, a10, .LBB102_49
	addx4	a10, a10, a6
	s32i.n	a15, a10, 0
	l8ui	a10, a1, 76
	addi.n	a14, a10, 1
	s8i	a14, a1, 76
	j	.LBB102_36
.LBB102_43:
	addi.n	a10, a2, 4
	addi	a11, a1, 4
	movi.n	a12, 76
	l32r	a8, .LCPI102_7
	callx8	a8
	movi.n	a8, 0
	s32i.n	a8, a2, 0
	retw.n
.LBB102_44:
	l32i.n	a8, a1, 0
	s32i.n	a8, a2, 0
	retw.n
.LBB102_45:
	movi.n	a11, 17
	l32r	a12, .LCPI102_1
	l32r	a8, .LCPI102_2
	callx8	a8
.LBB102_46:
	movi.n	a10, 17
	l32r	a12, .LCPI102_5
	l32r	a8, .LCPI102_6
	mov.n	a11, a10
	callx8	a8
.LBB102_47:
	movi.n	a8, 1
.LBB102_48:
	s32i.n	a8, a2, 0
	retw.n
.LBB102_49:
	movi.n	a11, 17
	l32r	a12, .LCPI102_3
	l32r	a8, .LCPI102_4
	callx8	a8
.Lfunc_end102:
	.size	_RNvMs1_NtNtCsjJ35ykBksse_12wanted_round17line_presentation6engineNtB5_6Shader7prepare, .Lfunc_end102-_RNvMs1_NtNtCsjJ35ykBksse_12wanted_round17line_presentation6engineNtB5_6Shader7prepare

	.literal_position
	.literal .LCPI103_0, .Lanon.666d57d7a9e5414bb3373626d290350f.164
	.literal .LCPI103_1, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.section	.text._RNvMs1_NtNtCsjJ35ykBksse_12wanted_round17line_presentation6engineNtB5_6Shader7prepare,"ax",@progbits
	.section	.text._RNvMs1_NtNtCsjJ35ykBksse_12wanted_round17line_presentation6engineNtB5_6Shader8schedule,"ax",@progbits
	.p2align	2
	.type	_RNvMs1_NtNtCsjJ35ykBksse_12wanted_round17line_presentation6engineNtB5_6Shader8schedule,@function
_RNvMs1_NtNtCsjJ35ykBksse_12wanted_round17line_presentation6engineNtB5_6Shader8schedule:
	entry	a1, 32
	mov.n	a8, a2
	movi.n	a2, 1
	beqz	a3, .LBB103_38
	l32i.n	a9, a8, 8
	bne	a9, a3, .LBB103_3
	movi.n	a9, 0
	j	.LBB103_35
.LBB103_3:
	l32i.n	a9, a8, 24
	bne	a9, a3, .LBB103_5
	movi.n	a9, 1
	j	.LBB103_35
.LBB103_5:
	l32i.n	a9, a8, 40
	bne	a9, a3, .LBB103_7
	movi.n	a9, 2
	j	.LBB103_35
.LBB103_7:
	l32i.n	a9, a8, 56
	bne	a9, a3, .LBB103_9
	movi.n	a9, 3
	j	.LBB103_35
.LBB103_9:
	l32i	a9, a8, 72
	bne	a9, a3, .LBB103_11
	movi.n	a9, 4
	j	.LBB103_35
.LBB103_11:
	l32i	a9, a8, 88
	bne	a9, a3, .LBB103_13
	movi.n	a9, 5
	j	.LBB103_35
.LBB103_13:
	l32i	a9, a8, 104
	bne	a9, a3, .LBB103_15
	movi.n	a9, 6
	j	.LBB103_35
.LBB103_15:
	l32i	a9, a8, 120
	bne	a9, a3, .LBB103_17
	movi.n	a9, 7
	j	.LBB103_35
.LBB103_17:
	l32i	a9, a8, 136
	bne	a9, a3, .LBB103_19
	movi.n	a9, 8
	j	.LBB103_35
.LBB103_19:
	l32i	a9, a8, 152
	bne	a9, a3, .LBB103_21
	movi.n	a9, 9
	j	.LBB103_35
.LBB103_21:
	l32i	a9, a8, 168
	bne	a9, a3, .LBB103_23
	movi.n	a9, 10
	j	.LBB103_35
.LBB103_23:
	l32i	a9, a8, 184
	bne	a9, a3, .LBB103_25
	movi.n	a9, 11
	j	.LBB103_35
.LBB103_25:
	l32i	a9, a8, 200
	bne	a9, a3, .LBB103_27
	movi.n	a9, 12
	j	.LBB103_35
.LBB103_27:
	l32i	a9, a8, 216
	bne	a9, a3, .LBB103_29
	movi.n	a9, 13
	j	.LBB103_35
.LBB103_29:
	l32i	a9, a8, 232
	bne	a9, a3, .LBB103_31
	movi.n	a9, 14
	j	.LBB103_35
.LBB103_31:
	l32i	a9, a8, 248
	bne	a9, a3, .LBB103_33
	movi.n	a9, 15
	j	.LBB103_35
.LBB103_33:
	l32i	a9, a8, 264
	bne	a9, a3, .LBB103_38
	movi.n	a9, 16
.LBB103_35:
	movi	a10, 321
	add.n	a11, a8, a10
	l8ui	a10, a11, 0
	movi.n	a12, 17
	beq	a10, a12, .LBB103_38
	movi.n	a12, 16
	bltu	a12, a10, .LBB103_39
	movi	a12, 304
	add.n	a8, a8, a12
	add.n	a8, a8, a10
	s8i	a9, a8, 0
	l8ui	a8, a11, 0
	addi.n	a8, a8, 1
	s8i	a8, a11, 0
	movi.n	a2, 0
.LBB103_38:
	retw.n
.LBB103_39:
	movi.n	a11, 17
	l32r	a12, .LCPI103_0
	l32r	a8, .LCPI103_1
	callx8	a8
.Lfunc_end103:
	.size	_RNvMs1_NtNtCsjJ35ykBksse_12wanted_round17line_presentation6engineNtB5_6Shader8schedule, .Lfunc_end103-_RNvMs1_NtNtCsjJ35ykBksse_12wanted_round17line_presentation6engineNtB5_6Shader8schedule

	.literal_position
	.literal .LCPI104_0, __gedf2
	.literal .LCPI104_1, 1077084160
	.literal .LCPI104_2, __ledf2
	.literal .LCPI104_3, 2312
	.literal .LCPI104_4, 117835012
	.literal .LCPI104_5, 50462976
	.literal .LCPI104_6, 1072693248
	.literal .LCPI104_7, 1068079513
	.literal .LCPI104_8, -1717986918
	.literal .LCPI104_9, 1069128089
	.literal .LCPI104_10, 1071015526
	.literal .LCPI104_11, 1717986918
	.literal .LCPI104_12, 1070176665
	.literal .LCPI104_13, 1237547
	.literal .LCPI104_14, .LJTI104_0
	.literal .LCPI104_15, 1070805811
	.literal .LCPI104_16, 858993459
	.literal .LCPI104_17, 1073217536
	.literal .LCPI104_18, 1260437
	.literal .LCPI104_19, 1257931
	.literal .LCPI104_20, 1255493
	.literal .LCPI104_21, 1247137
	.literal .LCPI104_22, 1246268
	.literal .LCPI104_23, 1071434956
	.literal .LCPI104_24, -858993459
	.literal .LCPI104_25, 1243905
	.literal .LCPI104_26, 1241285
	.literal .LCPI104_27, 1240273
	.literal .LCPI104_28, 1071644672
	.literal .LCPI104_29, 1239262
	.literal .LCPI104_30, 1071225241
	.literal .LCPI104_31, 1068792545
	.literal .LCPI104_32, 1202590843
	.literal .LCPI104_33, 1238658
	.section	.text._RNvMs1_NtNtCsjJ35ykBksse_12wanted_round17line_presentation6engineNtB5_6Shader8schedule,"ax",@progbits
	.section	.text._RNvMs2_NtCsjJ35ykBksse_12wanted_round12win_sequenceNtB5_11TextFilters6select,"ax",@progbits
	.global	_RNvMs2_NtCsjJ35ykBksse_12wanted_round12win_sequenceNtB5_11TextFilters6select
	.p2align	2
	.type	_RNvMs2_NtCsjJ35ykBksse_12wanted_round12win_sequenceNtB5_11TextFilters6select,@function
_RNvMs2_NtCsjJ35ykBksse_12wanted_round12win_sequenceNtB5_11TextFilters6select:
	entry	a1, 144
	movi.n	a8, -1
	s32i	a8, a2, 1012
	s32i	a8, a2, 1008
	s32i	a8, a2, 900
	s32i	a8, a2, 896
	s32i	a8, a2, 788
	s32i	a8, a2, 784
	s32i	a8, a2, 676
	s32i	a8, a2, 672
	s32i	a8, a2, 564
	s32i	a8, a2, 560
	s32i	a8, a2, 452
	s32i	a8, a2, 448
	s32i	a8, a2, 340
	s32i	a8, a2, 336
	s32i	a8, a2, 228
	s32i	a8, a2, 224
	s32i	a8, a2, 116
	s32i	a8, a2, 112
	s32i.n	a8, a2, 4
	s32i.n	a8, a2, 0
	movi	a9, 1124
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	movi	a9, 1120
	s32i.n	a2, a1, 20
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	movi	a10, 255
	and	a8, a4, a10
	addi	a9, a1, 88
	bnei	a8, 1, .LBB104_2
.LBB104_1:
	retw.n
.LBB104_2:
	l8ui	a11, a3, 9
	l8ui	a8, a3, 10
	or	a5, a11, a8
	movi.n	a9, 1
	xor	a4, a5, a9
	xor	a12, a8, a9
	and	a6, a11, a12
	l8ui	a11, a3, 16
	beqz	a11, .LBB104_4
	movi.n	a9, 0
	s32i	a9, a1, 76
	s32i	a9, a1, 72
	movi.n	a9, 1
	and	a10, a6, a9
	s8i	a10, a1, 81
	and	a9, a4, a9
	s8i	a9, a1, 80
	j	.LBB104_18
.LBB104_4:
	l8ui	a13, a3, 8
	l8ui	a11, a3, 14
	movi.n	a2, 0
	s32i	a11, a1, 68
	and	a11, a11, a9
	l8ui	a14, a3, 13
	mov.n	a15, a2
	bnez	a11, .LBB104_9
	and	a11, a14, a9
	mov.n	a15, a2
	bnez	a11, .LBB104_9
	and	a12, a13, a10
	l8ui	a10, a3, 12
	mov.n	a11, a9
	bne	a10, a12, .LBB104_8
	movi.n	a11, 0
.LBB104_8:
	or	a10, a11, a10
	or	a10, a10, a8
	xor	a15, a10, a9
.LBB104_9:
	movi.n	a7, 1
	and	a8, a8, a7
	beqz	a8, .LBB104_14
	l32i.n	a10, a3, 0
	l32i.n	a11, a3, 4
	l32r	a8, .LCPI104_0
	s32i.n	a10, a1, 52
	s32i.n	a11, a1, 48
	mov.n	a12, a2
	s32i.n	a13, a1, 60
	mov.n	a13, a2
	s32i	a15, a1, 64
	s32i.n	a14, a1, 56
	callx8	a8
	l32i.n	a14, a1, 56
	l32i.n	a13, a1, 60
	l32i	a15, a1, 64
	bltz	a10, .LBB104_14
	movi.n	a12, 0
	l32r	a13, .LCPI104_1
	l32r	a8, .LCPI104_2
	l32i.n	a10, a1, 52
	l32i.n	a11, a1, 48
	s32i.n	a12, a1, 52
	callx8	a8
	mov.n	a2, a7
	blt	a10, a7, .LBB104_13
	l32i.n	a2, a1, 52
.LBB104_13:
	l32i	a15, a1, 64
	l32i.n	a13, a1, 60
	l32i.n	a14, a1, 56
.LBB104_14:
	l32i	a8, a1, 68
	and	a8, a8, a7
	beqz	a8, .LBB104_16
	l8ui	a8, a3, 15
	xor	a9, a8, a7
	and	a13, a9, a6
	or	a8, a8, a5
	xor	a14, a8, a7
	movi.n	a11, 0
	mov.n	a12, a11
	mov.n	a9, a11
	mov.n	a10, a11
	j	.LBB104_17
.LBB104_16:
	xor	a8, a13, a7
	xor	a9, a14, a7
	and	a11, a6, a9
	l8ui	a12, a3, 12
	and	a10, a11, a12
	and	a10, a10, a8
	and	a9, a9, a4
	and	a9, a9, a12
	and	a9, a9, a8
	and	a12, a4, a13
	and	a11, a11, a13
	movi.n	a13, 0
	mov.n	a14, a13
.LBB104_17:
	movi.n	a8, 0
	s16i	a8, a1, 80
	and	a13, a13, a7
	s8i	a13, a1, 79
	and	a13, a14, a7
	s8i	a13, a1, 78
	and	a12, a12, a7
	s8i	a12, a1, 77
	and	a11, a11, a7
	s8i	a11, a1, 76
	and	a10, a10, a7
	s8i	a10, a1, 75
	and	a9, a9, a7
	s8i	a9, a1, 74
	and	a9, a2, a7
	s8i	a9, a1, 73
	and	a9, a15, a7
	s8i	a9, a1, 72
.LBB104_18:
	s8i	a8, a1, 82
	movi.n	a7, 0
	s32i	a7, a1, 108
	movi.n	a8, 10
	s8i	a8, a1, 106
	l32r	a8, .LCPI104_3
	s16i	a8, a1, 104
	l32r	a8, .LCPI104_4
	s32i	a8, a1, 100
	l32r	a8, .LCPI104_5
	s32i	a8, a1, 96
	addi	a8, a1, 88
	addi.n	a9, a8, 8
	movi.n	a8, 1
	s32i.n	a8, a1, 24
	l32r	a8, .LCPI104_14
	s32i.n	a8, a1, 12
	mov.n	a12, a7
	mov.n	a11, a7
	s32i.n	a9, a1, 16
	s32i.n	a7, a1, 8
	j	.LBB104_25
.LBB104_19:
	l32r	a8, .LCPI104_6
	s32i	a8, a1, 68
	movi.n	a15, 0
	l32r	a9, .LCPI104_7
	l32r	a11, .LCPI104_8
	l32r	a2, .LCPI104_9
	l32r	a5, .LCPI104_12
	l32r	a13, .LCPI104_26
	s32i	a15, a1, 64
	s32i.n	a11, a1, 60
	s32i.n	a11, a1, 36
.LBB104_20:
	l32i.n	a4, a1, 24
	mov.n	a14, a4
	s32i.n	a15, a1, 44
	s32i.n	a15, a1, 40
	s32i.n	a15, a1, 48
	s32i.n	a15, a1, 52
	s32i.n	a15, a1, 56
.LBB104_21:
	mov.n	a8, a15
	mov.n	a6, a11
.LBB104_22:
	mov.n	a7, a2
.LBB104_23:
	l32i.n	a10, a1, 20
	add.n	a10, a10, a12
	mov.n	a3, a2
	l32i	a2, a1, 68
	s32i.n	a2, a10, 44
	l32i.n	a2, a1, 56
	s32i.n	a2, a10, 40
	s32i.n	a8, a10, 36
	s32i.n	a4, a10, 32
	s32i.n	a7, a10, 28
	s32i.n	a6, a10, 24
	l32i.n	a7, a1, 8
	s32i.n	a7, a10, 20
	s32i.n	a7, a10, 16
	s32i.n	a9, a10, 12
	l32i.n	a8, a1, 36
	s32i.n	a8, a10, 8
	l32i.n	a8, a1, 44
	s32i.n	a8, a10, 4
	s32i.n	a14, a10, 0
	s32i	a5, a10, 100
	s32i	a11, a10, 96
	l32i	a8, a1, 64
	s32i	a8, a10, 92
	s32i	a15, a10, 88
	s32i	a3, a10, 84
	l32i.n	a8, a1, 60
	s32i	a8, a10, 80
	l32i.n	a8, a1, 48
	s32i	a8, a10, 76
	l32i.n	a8, a1, 40
	s32i	a8, a10, 72
	s32i.n	a7, a10, 48
	s32i.n	a7, a10, 52
	s32i.n	a7, a10, 56
	s32i.n	a7, a10, 60
	l32r	a8, .LCPI104_9
	s32i	a8, a10, 68
	l32r	a8, .LCPI104_8
	s32i	a8, a10, 64
	l32i.n	a8, a1, 32
	s8i	a8, a10, 109
	l32i.n	a8, a1, 52
	s8i	a8, a10, 108
	s32i	a13, a10, 104
	l32i.n	a9, a1, 16
	l32i.n	a11, a1, 28
.LBB104_24:
	addi.n	a11, a11, 1
	addi	a12, a12, 112
	movi	a8, 1232
	bne	a12, a8, .LBB104_25
	j	.LBB104_1
.LBB104_25:
	add.n	a8, a9, a11
	l8ui	a10, a8, 0
	addi	a8, a1, 72
	add.n	a8, a8, a11
	l8ui	a8, a8, 0
	beqz	a8, .LBB104_24
	s32i.n	a11, a1, 28
	l32r	a8, .LCPI104_6
	s32i	a8, a1, 68
	l32r	a9, .LCPI104_7
	l32r	a11, .LCPI104_8
	l32r	a2, .LCPI104_9
	l32r	a8, .LCPI104_10
	s32i	a8, a1, 64
	l32r	a15, .LCPI104_11
	l32r	a5, .LCPI104_12
	l32r	a13, .LCPI104_13
	l32i.n	a8, a1, 12
	s32i.n	a10, a1, 32
	addx4	a8, a10, a8
	l32i.n	a10, a8, 0
	s32i.n	a11, a1, 60
	s32i.n	a11, a1, 36
	l32i.n	a4, a1, 24
	mov.n	a14, a4
	s32i.n	a7, a1, 44
	s32i.n	a7, a1, 40
	s32i.n	a7, a1, 48
	s32i.n	a7, a1, 52
	s32i.n	a7, a1, 56
	mov.n	a8, a7
	mov.n	a6, a11
	mov.n	a7, a2
	jx	a10
.LBB104_27:
	l32r	a7, .LCPI104_30
	l32r	a6, .LCPI104_8
	l32r	a8, .LCPI104_6
	s32i	a8, a1, 68
	movi.n	a15, 0
	l32r	a5, .LCPI104_31
	l32r	a11, .LCPI104_32
	l32r	a13, .LCPI104_33
	s32i	a15, a1, 64
	s32i.n	a11, a1, 60
	mov.n	a2, a5
	s32i.n	a15, a1, 36
	mov.n	a9, a15
	l32i.n	a4, a1, 24
	mov.n	a14, a4
	s32i.n	a15, a1, 44
	s32i.n	a15, a1, 40
	s32i.n	a15, a1, 48
	s32i.n	a15, a1, 52
	s32i.n	a15, a1, 56
	mov.n	a8, a15
	j	.LBB104_23
.LBB104_28:
	l32r	a8, .LCPI104_15
	s32i	a8, a1, 68
	l32r	a8, .LCPI104_16
	s32i.n	a8, a1, 56
	movi.n	a15, 0
	movi.n	a14, 1
	l32r	a9, .LCPI104_17
	l32r	a2, .LCPI104_12
	l32r	a11, .LCPI104_8
	l32r	a5, .LCPI104_9
	l32r	a13, .LCPI104_19
	j	.LBB104_36
.LBB104_29:
	l32r	a8, .LCPI104_6
	s32i	a8, a1, 68
	movi.n	a15, 0
	l32r	a9, .LCPI104_28
	l32r	a2, .LCPI104_9
	l32r	a11, .LCPI104_8
	l32r	a5, .LCPI104_12
	l32r	a13, .LCPI104_29
	s32i	a15, a1, 64
	s32i.n	a11, a1, 60
	s32i.n	a15, a1, 36
	j	.LBB104_20
.LBB104_30:
	l32r	a8, .LCPI104_6
	s32i	a8, a1, 68
	movi.n	a15, 0
	l32r	a2, .LCPI104_9
	l32r	a11, .LCPI104_8
	l32r	a5, .LCPI104_12
	l32r	a13, .LCPI104_27
	s32i	a15, a1, 64
	s32i.n	a11, a1, 60
	s32i.n	a11, a1, 36
	mov.n	a9, a2
	j	.LBB104_20
.LBB104_31:
	movi.n	a15, 0
	l32r	a2, .LCPI104_15
	l32r	a6, .LCPI104_16
	l32r	a5, .LCPI104_9
	l32r	a11, .LCPI104_8
	l32r	a13, .LCPI104_21
	movi.n	a8, 1
	s32i.n	a8, a1, 52
	s32i	a15, a1, 64
	mov.n	a14, a15
	s32i.n	a15, a1, 44
	s32i.n	a15, a1, 40
	s32i.n	a15, a1, 48
	s32i.n	a6, a1, 56
	s32i	a2, a1, 68
	mov.n	a4, a15
	j	.LBB104_33
.LBB104_32:
	l32r	a8, .LCPI104_7
	s32i.n	a8, a1, 48
	l32r	a11, .LCPI104_8
	movi.n	a15, 0
	movi.n	a14, 1
	l32r	a9, .LCPI104_23
	l32r	a8, .LCPI104_24
	s32i.n	a8, a1, 36
	l32r	a2, .LCPI104_15
	l32r	a6, .LCPI104_16
	l32r	a5, .LCPI104_9
	l32r	a13, .LCPI104_25
	s32i	a15, a1, 64
	s32i.n	a15, a1, 44
	s32i.n	a11, a1, 40
	s32i.n	a14, a1, 52
	s32i.n	a6, a1, 56
	s32i	a2, a1, 68
	mov.n	a4, a14
.LBB104_33:
	mov.n	a8, a15
	s32i.n	a6, a1, 60
	j	.LBB104_22
.LBB104_34:
	movi.n	a15, 0
	movi.n	a4, 1
	l32r	a8, .LCPI104_15
	s32i	a8, a1, 68
	l32r	a8, .LCPI104_16
	s32i.n	a8, a1, 56
	l32r	a2, .LCPI104_12
	l32r	a11, .LCPI104_8
	l32r	a5, .LCPI104_9
	l32r	a13, .LCPI104_22
	s32i	a15, a1, 64
	s32i.n	a11, a1, 60
	mov.n	a14, a15
	s32i.n	a15, a1, 44
	s32i.n	a15, a1, 40
	s32i.n	a15, a1, 48
	s32i.n	a4, a1, 52
	j	.LBB104_21
.LBB104_35:
	l32r	a8, .LCPI104_15
	s32i	a8, a1, 68
	l32r	a8, .LCPI104_16
	s32i.n	a8, a1, 56
	movi.n	a15, 0
	movi.n	a14, 1
	l32r	a9, .LCPI104_17
	l32r	a2, .LCPI104_12
	l32r	a11, .LCPI104_8
	l32r	a5, .LCPI104_9
	l32r	a13, .LCPI104_18
.LBB104_36:
	s32i	a15, a1, 64
	s32i.n	a11, a1, 60
	s32i.n	a15, a1, 36
	s32i.n	a15, a1, 44
	s32i.n	a11, a1, 40
	s32i.n	a5, a1, 48
	j	.LBB104_38
.LBB104_37:
	l32r	a8, .LCPI104_15
	s32i	a8, a1, 68
	l32r	a8, .LCPI104_16
	s32i.n	a8, a1, 56
	movi.n	a15, 0
	movi.n	a14, 1
	l32r	a9, .LCPI104_17
	l32r	a2, .LCPI104_12
	l32r	a11, .LCPI104_8
	l32r	a5, .LCPI104_9
	l32r	a13, .LCPI104_20
	s32i	a15, a1, 64
	s32i.n	a11, a1, 60
	s32i.n	a15, a1, 36
	s32i.n	a15, a1, 44
	s32i.n	a15, a1, 40
	s32i.n	a15, a1, 48
.LBB104_38:
	s32i.n	a14, a1, 52
	mov.n	a4, a14
	j	.LBB104_21
.Lfunc_end104:
	.size	_RNvMs2_NtCsjJ35ykBksse_12wanted_round12win_sequenceNtB5_11TextFilters6select, .Lfunc_end104-_RNvMs2_NtCsjJ35ykBksse_12wanted_round12win_sequenceNtB5_11TextFilters6select
	.section	.rodata._RNvMs2_NtCsjJ35ykBksse_12wanted_round12win_sequenceNtB5_11TextFilters6select,"a",@progbits
	.p2align	2, 0x0
.LJTI104_0:
	.word	.LBB104_23
	.word	.LBB104_27
	.word	.LBB104_29
	.word	.LBB104_30
	.word	.LBB104_19
	.word	.LBB104_32
	.word	.LBB104_34
	.word	.LBB104_31
	.word	.LBB104_37
	.word	.LBB104_28
	.word	.LBB104_35

	.section	.text._RNvMs2_NtCsjJ35ykBksse_12wanted_round13reel_producerNtB5_8Producer12stopped_mask,"ax",@progbits
	.global	_RNvMs2_NtCsjJ35ykBksse_12wanted_round13reel_producerNtB5_8Producer12stopped_mask
	.p2align	2
	.type	_RNvMs2_NtCsjJ35ykBksse_12wanted_round13reel_producerNtB5_8Producer12stopped_mask,@function
_RNvMs2_NtCsjJ35ykBksse_12wanted_round13reel_producerNtB5_8Producer12stopped_mask:
	entry	a1, 32
	movi	a8, 1009
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	movi	a9, 1010
	add.n	a9, a2, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 1
	or	a8, a9, a8
	movi	a9, 1011
	add.n	a9, a2, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 2
	or	a8, a9, a8
	movi	a9, 1012
	add.n	a9, a2, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 3
	or	a8, a9, a8
	movi	a9, 1013
	add.n	a9, a2, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 4
	or	a2, a9, a8
	retw.n
.Lfunc_end105:
	.size	_RNvMs2_NtCsjJ35ykBksse_12wanted_round13reel_producerNtB5_8Producer12stopped_mask, .Lfunc_end105-_RNvMs2_NtCsjJ35ykBksse_12wanted_round13reel_producerNtB5_8Producer12stopped_mask

	.literal_position
	.literal .LCPI149_0, 33554431
	.literal .LCPI149_1, .Lanon.666d57d7a9e5414bb3373626d290350f.58
	.literal .LCPI149_2, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI149_3, 21562
	.literal .LCPI149_4, 21568
	.literal .LCPI149_5, 21569
	.literal .LCPI149_6, memcpy
	.literal .LCPI149_7, .Lanon.666d57d7a9e5414bb3373626d290350f.196
	.literal .LCPI149_8, memcpy
	.literal .LCPI149_9, 21528
	.literal .LCPI149_10, 65535
	.literal .LCPI149_11, 1431655765
	.literal .LCPI149_12, 858993459
	.literal .LCPI149_13, 252645135
	.literal .LCPI149_14, 16843009
	.literal .LCPI149_15, 21644
	.literal .LCPI149_16, memset
	.literal .LCPI149_17, 21532
	.literal .LCPI149_18, 21536
	.literal .LCPI149_19, 21540
	.literal .LCPI149_20, 21544
	.literal .LCPI149_21, 21548
	.literal .LCPI149_22, 21552
	.literal .LCPI149_23, 1069128089
	.literal .LCPI149_24, -1717986918
	.literal .LCPI149_25, .LJTI149_0
	.literal .LCPI149_26, 1069757235
	.literal .LCPI149_27, 1070176665
	.literal .LCPI149_28, __adddf3
	.literal .LCPI149_29, __gedf2
	.literal .LCPI149_30, __adddf3
	.literal .LCPI149_31, __adddf3
	.literal .LCPI149_32, __gedf2
	.literal .LCPI149_33, 1074266112
	.literal .LCPI149_34, __muldf3
	.literal .LCPI149_35, __adddf3
	.literal .LCPI149_36, __gedf2
	.literal .LCPI149_37, 21557
	.literal .LCPI149_38, 21645
	.literal .LCPI149_39, 21564
	.literal .LCPI149_40, 21561
	.literal .LCPI149_41, 21556
	.literal .LCPI149_42, __floatunsidf
	.literal .LCPI149_43, __muldf3
	.literal .LCPI149_44, _RNvMs1_NtNtCsjJ35ykBksse_12wanted_round17line_presentation6engineNtB5_6Shader3add
	.literal .LCPI149_45, __gtdf2
	.literal .LCPI149_46, _RNvMs1_NtNtCsjJ35ykBksse_12wanted_round17line_presentation6engineNtB5_6Shader7prepare
	.literal .LCPI149_47, _RNvMs1_NtNtCsjJ35ykBksse_12wanted_round17line_presentation6engineNtB5_6Shader14finish_prepare
	.literal .LCPI149_48, _RNvMs1_NtNtCsjJ35ykBksse_12wanted_round17line_presentation6engineNtB5_6Shader8schedule
	.literal .LCPI149_49, 21559
	.literal .LCPI149_50, 21565
	.section	.text._RNvMs_NtCsjJ35ykBksse_12wanted_round13feature_introNtB4_4Pack4open,"ax",@progbits
	.section	.text._RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor10initialize,"ax",@progbits
	.global	_RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor10initialize
	.p2align	2
	.type	_RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor10initialize,@function
_RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor10initialize:
	entry	a1, 176
	s32i.n	a3, a1, 40
	l32r	a8, .LCPI149_0
	movi.n	a11, 1
	movi.n	a9, 0
	s32i.n	a5, a1, 48
	bltu	a8, a5, .LBB149_3
	movi	a12, 255
	and	a8, a6, a12
	movi.n	a10, 75
	s32i.n	a8, a1, 56
	s32i.n	a10, a1, 44
	bgeu	a10, a8, .LBB149_4
	s8i	a11, a2, 1
	s8i	a11, a2, 0
	retw.n
.LBB149_3:
	s8i	a9, a2, 1
	s8i	a11, a2, 0
	retw.n
.LBB149_4:
	l8ui	a8, a7, 0
	movi.n	a10, 4
	bgeu	a10, a8, .LBB149_5
	j	.LBB149_105
.LBB149_5:
	l8ui	a8, a7, 1
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_6
	j	.LBB149_105
.LBB149_6:
	l8ui	a8, a7, 2
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_7
	j	.LBB149_105
.LBB149_7:
	l8ui	a8, a7, 3
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_8
	j	.LBB149_105
.LBB149_8:
	l8ui	a8, a7, 4
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_9
	j	.LBB149_105
.LBB149_9:
	l8ui	a8, a7, 5
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_10
	j	.LBB149_105
.LBB149_10:
	l8ui	a8, a7, 6
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_11
	j	.LBB149_105
.LBB149_11:
	l8ui	a8, a7, 7
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_12
	j	.LBB149_105
.LBB149_12:
	l8ui	a8, a7, 8
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_13
	j	.LBB149_105
.LBB149_13:
	l8ui	a8, a7, 9
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_14
	j	.LBB149_105
.LBB149_14:
	l8ui	a8, a7, 10
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_15
	j	.LBB149_105
.LBB149_15:
	l8ui	a8, a7, 11
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_16
	j	.LBB149_105
.LBB149_16:
	l8ui	a8, a7, 12
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_17
	j	.LBB149_105
.LBB149_17:
	l8ui	a8, a7, 13
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_18
	j	.LBB149_105
.LBB149_18:
	l8ui	a8, a7, 14
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_19
	j	.LBB149_105
.LBB149_19:
	l8ui	a8, a7, 15
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_20
	j	.LBB149_105
.LBB149_20:
	l8ui	a8, a7, 16
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_21
	j	.LBB149_105
.LBB149_21:
	l8ui	a8, a7, 17
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_22
	j	.LBB149_105
.LBB149_22:
	l8ui	a8, a7, 18
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_23
	j	.LBB149_105
.LBB149_23:
	l8ui	a8, a7, 19
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_24
	j	.LBB149_105
.LBB149_24:
	l8ui	a8, a7, 20
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_25
	j	.LBB149_105
.LBB149_25:
	l8ui	a8, a7, 21
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_26
	j	.LBB149_105
.LBB149_26:
	l8ui	a8, a7, 22
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_27
	j	.LBB149_105
.LBB149_27:
	l8ui	a8, a7, 23
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_28
	j	.LBB149_105
.LBB149_28:
	l8ui	a8, a7, 24
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_29
	j	.LBB149_105
.LBB149_29:
	l8ui	a8, a7, 25
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_30
	j	.LBB149_105
.LBB149_30:
	l8ui	a8, a7, 26
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_31
	j	.LBB149_105
.LBB149_31:
	l8ui	a8, a7, 27
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_32
	j	.LBB149_105
.LBB149_32:
	l8ui	a8, a7, 28
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_33
	j	.LBB149_105
.LBB149_33:
	l8ui	a8, a7, 29
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_34
	j	.LBB149_105
.LBB149_34:
	l8ui	a8, a7, 30
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_35
	j	.LBB149_105
.LBB149_35:
	l8ui	a8, a7, 31
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_36
	j	.LBB149_105
.LBB149_36:
	l8ui	a8, a7, 32
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_37
	j	.LBB149_105
.LBB149_37:
	l8ui	a8, a7, 33
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_38
	j	.LBB149_105
.LBB149_38:
	l8ui	a8, a7, 34
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_39
	j	.LBB149_105
.LBB149_39:
	l8ui	a8, a7, 35
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_40
	j	.LBB149_105
.LBB149_40:
	l8ui	a8, a7, 36
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_41
	j	.LBB149_105
.LBB149_41:
	l8ui	a8, a7, 37
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_42
	j	.LBB149_105
.LBB149_42:
	l8ui	a8, a7, 38
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_43
	j	.LBB149_105
.LBB149_43:
	l8ui	a8, a7, 39
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_44
	j	.LBB149_105
.LBB149_44:
	l8ui	a8, a7, 40
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_45
	j	.LBB149_105
.LBB149_45:
	l8ui	a8, a7, 41
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_46
	j	.LBB149_105
.LBB149_46:
	l8ui	a8, a7, 42
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_47
	j	.LBB149_105
.LBB149_47:
	l8ui	a8, a7, 43
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_48
	j	.LBB149_105
.LBB149_48:
	l8ui	a8, a7, 44
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_49
	j	.LBB149_105
.LBB149_49:
	l8ui	a8, a7, 45
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_50
	j	.LBB149_105
.LBB149_50:
	l8ui	a8, a7, 46
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_51
	j	.LBB149_105
.LBB149_51:
	l8ui	a8, a7, 47
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_52
	j	.LBB149_105
.LBB149_52:
	l8ui	a8, a7, 48
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_53
	j	.LBB149_105
.LBB149_53:
	l8ui	a8, a7, 49
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_54
	j	.LBB149_105
.LBB149_54:
	l8ui	a8, a7, 50
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_55
	j	.LBB149_105
.LBB149_55:
	l8ui	a8, a7, 51
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_56
	j	.LBB149_105
.LBB149_56:
	l8ui	a8, a7, 52
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_57
	j	.LBB149_105
.LBB149_57:
	l8ui	a8, a7, 53
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_58
	j	.LBB149_105
.LBB149_58:
	l8ui	a8, a7, 54
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_59
	j	.LBB149_105
.LBB149_59:
	l8ui	a8, a7, 55
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_60
	j	.LBB149_105
.LBB149_60:
	l8ui	a8, a7, 56
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_61
	j	.LBB149_105
.LBB149_61:
	l8ui	a8, a7, 57
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_62
	j	.LBB149_105
.LBB149_62:
	l8ui	a8, a7, 58
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_63
	j	.LBB149_105
.LBB149_63:
	l8ui	a8, a7, 59
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_64
	j	.LBB149_105
.LBB149_64:
	l8ui	a8, a7, 60
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_65
	j	.LBB149_105
.LBB149_65:
	l8ui	a8, a7, 61
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_66
	j	.LBB149_105
.LBB149_66:
	l8ui	a8, a7, 62
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_67
	j	.LBB149_105
.LBB149_67:
	l8ui	a8, a7, 63
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_68
	j	.LBB149_105
.LBB149_68:
	l8ui	a8, a7, 64
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_69
	j	.LBB149_105
.LBB149_69:
	l8ui	a8, a7, 65
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_70
	j	.LBB149_105
.LBB149_70:
	l8ui	a8, a7, 66
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_71
	j	.LBB149_105
.LBB149_71:
	l8ui	a8, a7, 67
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_72
	j	.LBB149_105
.LBB149_72:
	l8ui	a8, a7, 68
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_73
	j	.LBB149_105
.LBB149_73:
	l8ui	a8, a7, 69
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_74
	j	.LBB149_105
.LBB149_74:
	l8ui	a8, a7, 70
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_75
	j	.LBB149_105
.LBB149_75:
	l8ui	a8, a7, 71
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_76
	j	.LBB149_105
.LBB149_76:
	l8ui	a8, a7, 72
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_77
	j	.LBB149_105
.LBB149_77:
	l8ui	a8, a7, 73
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_78
	j	.LBB149_105
.LBB149_78:
	l8ui	a8, a7, 74
	and	a8, a8, a12
	bgeu	a10, a8, .LBB149_79
	j	.LBB149_105
.LBB149_79:
	s32i.n	a4, a1, 24
	s32i.n	a9, a1, 52
	s32i.n	a2, a1, 8
	addi.n	a8, a6, -1
	s32i.n	a12, a1, 12
	and	a8, a8, a12
	movi.n	a9, 3
	s32i.n	a9, a1, 28
	l32i.n	a2, a1, 40
	bgeu	a10, a8, .LBB149_80
	j	.LBB149_106
.LBB149_80:
	movi.n	a8, 2
	s32i.n	a8, a1, 20
	addi.n	a8, a7, 2
	s32i.n	a8, a1, 32
	movi.n	a12, 0
	movi.n	a8, 15
	s32i.n	a8, a1, 36
	movi.n	a15, 1
	movi.n	a6, 5
	s32i.n	a12, a1, 52
	mov.n	a4, a12
	mov.n	a3, a12
	movi.n	a5, 1
	j	.LBB149_82
.LBB149_81:
	addi.n	a4, a4, 5
	l32i.n	a9, a1, 52
	or	a9, a8, a9
	s32i.n	a9, a1, 52
	addi.n	a3, a3, 1
	l32i.n	a8, a1, 44
	bne	a4, a8, .LBB149_82
	j	.LBB149_106
.LBB149_82:
	mov.n	a13, a12
	l32i.n	a8, a1, 56
	beqz	a8, .LBB149_103
	l32i.n	a8, a1, 32
	add.n	a11, a8, a4
	addi	a8, a11, -2
	l8ui	a8, a8, 0
	mull	a8, a8, a6
	movi.n	a9, 31
	and	a8, a8, a9
	ssl	a8
	sll	a8, a15
	l32i.n	a13, a1, 48
	and	a8, a8, a13
	movi.n	a14, 0
	mov.n	a13, a15
	bne	a8, a14, .LBB149_85
	mov.n	a13, a14
.LBB149_85:
	beqz	a8, .LBB149_103
	l32i.n	a8, a1, 56
	bnei	a8, 1, .LBB149_87
	j	.LBB149_103
.LBB149_87:
	addi.n	a8, a11, -1
	l8ui	a8, a8, 0
	mull	a8, a8, a6
	addi.n	a8, a8, 1
	and	a8, a8, a9
	movi.n	a13, 1
	ssl	a8
	sll	a8, a13
	l32i.n	a14, a1, 48
	and	a8, a8, a14
	movi.n	a14, 0
	beq	a8, a14, .LBB149_89
	l32i.n	a13, a1, 20
.LBB149_89:
	beqz	a8, .LBB149_103
	l32i.n	a8, a1, 56
	bnei	a8, 2, .LBB149_91
	j	.LBB149_103
.LBB149_91:
	l8ui	a8, a11, 0
	mull	a8, a8, a6
	addi.n	a8, a8, 2
	and	a8, a8, a9
	ssl	a8
	sll	a8, a5
	l32i.n	a13, a1, 48
	and	a8, a8, a13
	beq	a8, a14, .LBB149_93
	l32i.n	a13, a1, 28
	bnez	a8, .LBB149_94
	j	.LBB149_103
.LBB149_93:
	movi.n	a13, 2
	beqz	a8, .LBB149_103
.LBB149_94:
	l32i.n	a8, a1, 56
	beqi	a8, 3, .LBB149_103
	l8ui	a8, a11, 1
	mull	a8, a8, a6
	addi.n	a8, a8, 3
	and	a8, a8, a9
	ssl	a8
	sll	a8, a5
	l32i.n	a13, a1, 48
	and	a8, a8, a13
	beq	a8, a14, .LBB149_97
	mov.n	a13, a10
	bnez	a8, .LBB149_98
	j	.LBB149_103
.LBB149_97:
	movi.n	a13, 3
	beqz	a8, .LBB149_103
.LBB149_98:
	l32i.n	a8, a1, 56
	beqi	a8, 4, .LBB149_103
	l8ui	a8, a11, 2
	mull	a8, a8, a6
	addi.n	a8, a8, 4
	and	a8, a8, a9
	ssl	a8
	sll	a8, a5
	l32i.n	a9, a1, 48
	and	a8, a8, a9
	beq	a8, a14, .LBB149_101
	mov.n	a13, a6
	bnez	a8, .LBB149_102
	j	.LBB149_103
.LBB149_101:
	movi.n	a13, 4
	beqz	a8, .LBB149_103
.LBB149_102:
	l32i.n	a8, a1, 56
	beqi	a8, 5, .LBB149_103
	j	.LBB149_148
.LBB149_103:
	l32i.n	a8, a1, 36
	and	a8, a3, a8
	ssl	a8
	sll	a9, a15
	mov.n	a8, a12
	l32i.n	a11, a1, 56
	bgeu	a13, a11, .LBB149_104
	j	.LBB149_81
.LBB149_104:
	mov.n	a8, a9
	j	.LBB149_81
.LBB149_105:
	movi.n	a8, 2
	s8i	a8, a2, 1
	s8i	a11, a2, 0
	retw.n
.LBB149_106:
	l32r	a8, .LCPI149_3
	add.n	a8, a2, a8
	l32i.n	a3, a1, 52
	s16i	a3, a8, 0
	l32r	a8, .LCPI149_4
	add.n	a8, a2, a8
	l32i.n	a9, a1, 24
	s8i	a9, a8, 0
	l32r	a8, .LCPI149_5
	add.n	a10, a2, a8
	movi.n	a12, 75
	l32r	a8, .LCPI149_6
	mov.n	a11, a7
	callx8	a8
	movi	a5, 888
	add.n	a8, a2, a5
	s32i.n	a8, a1, 56
	l32r	a6, .LCPI149_7
	movi	a9, 344
	l32r	a4, .LCPI149_8
.LBB149_107:
	add.n	a10, a2, a5
	mov.n	a11, a6
	mov.n	a7, a9
	mov.n	a12, a7
	callx8	a4
	mov.n	a9, a7
	add.n	a5, a5, a9
	l32r	a8, .LCPI149_9
	bne	a5, a8, .LBB149_107
	l32r	a8, .LCPI149_10
	s32i.n	a3, a1, 52
	and	a6, a3, a8
	srli	a8, a6, 1
	l32r	a9, .LCPI149_11
	and	a8, a8, a9
	sub	a8, a6, a8
	l32r	a9, .LCPI149_12
	and	a10, a8, a9
	srli	a8, a8, 2
	and	a8, a8, a9
	add.n	a8, a10, a8
	srli	a9, a8, 4
	add.n	a8, a8, a9
	l32r	a9, .LCPI149_13
	and	a8, a8, a9
	l32r	a9, .LCPI149_14
	mull	a8, a8, a9
	extui	a8, a8, 22, 10
	movi	a9, 252
	and	a8, a8, a9
	l32r	a9, .LCPI149_15
	add.n	a9, a2, a9
	s8i	a8, a9, 0
	addi	a10, a2, 16
	movi.n	a5, 0
	movi	a12, 768
	l32r	a8, .LCPI149_16
	mov.n	a11, a5
	callx8	a8
	l32r	a8, .LCPI149_9
	add.n	a8, a2, a8
	s32i.n	a5, a8, 0
	l32r	a8, .LCPI149_17
	add.n	a8, a2, a8
	s32i.n	a5, a8, 0
	l32r	a8, .LCPI149_18
	add.n	a8, a2, a8
	s32i.n	a5, a8, 0
	l32r	a8, .LCPI149_19
	add.n	a8, a2, a8
	s32i.n	a5, a8, 0
	l32r	a8, .LCPI149_20
	add.n	a8, a2, a8
	s32i.n	a5, a8, 0
	l32r	a8, .LCPI149_21
	add.n	a8, a2, a8
	s32i.n	a5, a8, 0
	l32r	a8, .LCPI149_22
	add.n	a8, a2, a8
	movi.n	a9, 1
	s32i.n	a9, a1, 44
	s32i.n	a9, a8, 0
	movi.n	a3, -1
	s32i.n	a5, a1, 16
	beqz	a6, .LBB149_111
	s32i.n	a3, a1, 36
	l32i.n	a8, a1, 24
	l32i.n	a9, a1, 12
	and	a8, a8, a9
	l32r	a13, .LCPI149_23
	l32r	a4, .LCPI149_24
	l32r	a9, .LCPI149_25
	addx4	a8, a8, a9
	l32i.n	a8, a8, 0
	mov.n	a3, a4
	mov.n	a6, a13
	jx	a8
.LBB149_110:
	movi.n	a4, 0
	mov.n	a13, a4
	mov.n	a3, a4
	mov.n	a6, a4
	j	.LBB149_114
.LBB149_111:
	mov.n	a8, a5
	mov.n	a13, a5
	l32i.n	a11, a1, 24
	l32i.n	a12, a1, 12
	l32i.n	a9, a1, 44
	j	.LBB149_127
.LBB149_112:
	l32r	a6, .LCPI149_26
	l32r	a3, .LCPI149_12
	l32r	a13, .LCPI149_23
	l32r	a4, .LCPI149_24
	j	.LBB149_114
.LBB149_113:
	l32r	a6, .LCPI149_27
	l32r	a3, .LCPI149_24
	movi.n	a4, 0
	mov.n	a13, a4
.LBB149_114:
	l32r	a8, .LCPI149_28
	mov.n	a10, a3
	mov.n	a11, a6
	mov.n	a12, a4
	s32i.n	a13, a1, 4
	callx8	a8
	mov.n	a13, a6
	mov.n	a5, a10
	mov.n	a6, a11
	l32r	a8, .LCPI149_29
	mov.n	a12, a3
	s32i.n	a13, a1, 32
	callx8	a8
	s32i.n	a3, a1, 20
	s32i.n	a3, a1, 48
	l32i.n	a8, a1, 36
	bge	a8, a10, .LBB149_116
	s32i.n	a5, a1, 48
.LBB149_116:
	l32i.n	a5, a1, 32
	mov.n	a3, a5
	bge	a8, a10, .LBB149_118
	mov.n	a3, a6
.LBB149_118:
	l32r	a8, .LCPI149_30
	mov.n	a10, a4
	l32i.n	a11, a1, 4
	mov.n	a12, a4
	mov.n	a13, a11
	callx8	a8
	mov.n	a12, a10
	mov.n	a13, a11
	l32r	a8, .LCPI149_31
	l32i.n	a10, a1, 20
	mov.n	a11, a5
	callx8	a8
	mov.n	a5, a10
	mov.n	a6, a11
	l32r	a8, .LCPI149_32
	l32i.n	a12, a1, 48
	mov.n	a13, a3
	callx8	a8
	l32i.n	a8, a1, 36
	bge	a8, a10, .LBB149_120
	s32i.n	a5, a1, 48
.LBB149_120:
	bge	a8, a10, .LBB149_122
	mov.n	a3, a6
.LBB149_122:
	movi.n	a12, 0
	l32r	a13, .LCPI149_33
	l32r	a8, .LCPI149_34
	mov.n	a10, a4
	l32i.n	a11, a1, 4
	s32i.n	a12, a1, 4
	callx8	a8
	mov.n	a12, a10
	mov.n	a13, a11
	l32r	a8, .LCPI149_35
	l32i.n	a10, a1, 20
	l32i.n	a11, a1, 32
	callx8	a8
	mov.n	a6, a10
	mov.n	a5, a11
	l32r	a8, .LCPI149_36
	l32i.n	a12, a1, 48
	mov.n	a4, a3
	mov.n	a13, a3
	callx8	a8
	l32i.n	a3, a1, 36
	bge	a3, a10, .LBB149_124
	mov.n	a4, a5
.LBB149_124:
	l32i.n	a11, a1, 24
	l32i.n	a12, a1, 12
	bge	a3, a10, .LBB149_126
	s32i.n	a6, a1, 48
.LBB149_126:
	l32i.n	a9, a1, 44
	mov.n	a8, a9
	l32i.n	a5, a1, 16
	l32i.n	a13, a1, 4
.LBB149_127:
	l32i.n	a10, a1, 48
	s32i.n	a10, a2, 8
	s32i.n	a8, a2, 0
	s32i	a3, a2, 784
	l32r	a8, .LCPI149_37
	add.n	a8, a2, a8
	s8i	a5, a8, 3
	s8i	a5, a8, 2
	s8i	a5, a8, 1
	s8i	a5, a8, 0
	s32i.n	a4, a2, 12
	s32i.n	a13, a2, 4
	l32r	a8, .LCPI149_38
	add.n	a8, a2, a8
	s8i	a5, a8, 0
	l32r	a8, .LCPI149_39
	add.n	a8, a2, a8
	s32i.n	a9, a8, 0
	l32r	a8, .LCPI149_10
	l32i.n	a10, a1, 52
	and	a8, a10, a8
	l32i.n	a6, a1, 56
	bne	a8, a5, .LBB149_129
	mov.n	a9, a5
.LBB149_129:
	l32r	a10, .LCPI149_40
	add.n	a10, a2, a10
	s8i	a9, a10, 0
	l32i.n	a9, a1, 44
	beq	a8, a5, .LBB149_131
	mov.n	a9, a5
.LBB149_131:
	l32r	a8, .LCPI149_41
	add.n	a8, a2, a8
	s8i	a9, a8, 0
	movi.n	a8, 60
	s32i.n	a8, a1, 48
	l32r	a8, .LCPI149_42
	s32i.n	a8, a1, 32
	and	a8, a11, a12
	s32i.n	a8, a1, 36
	movi.n	a8, 46
	s32i.n	a8, a1, 24
	l32r	a8, .LCPI149_43
	s32i.n	a8, a1, 20
	mov.n	a3, a5
	mov.n	a11, a7
	l32i.n	a5, a1, 44
	j	.LBB149_134
.LBB149_132:
	l32r	a8, .LCPI149_48
	l32i.n	a6, a1, 56
	mov.n	a10, a6
	mov.n	a11, a4
	callx8	a8
	l32i.n	a2, a1, 40
	mov.n	a11, a7
	l32i.n	a5, a1, 44
	bnez	a10, .LBB149_141
.LBB149_133:
	addi.n	a3, a3, 1
	add.n	a6, a6, a11
	l32i.n	a8, a1, 48
	bne	a3, a8, .LBB149_134
	j	.LBB149_142
.LBB149_134:
	l32r	a8, .LCPI149_3
	add.n	a8, a2, a8
	l16ui	a8, a8, 0
	srli	a9, a3, 2
	ssr	a9
	srl	a8, a8
	and	a8, a8, a5
	beqz	a8, .LBB149_133
	l32r	a8, .LCPI149_22
	add.n	a8, a2, a8
	l32i.n	a4, a8, 0
	addi.n	a9, a4, 1
	s32i.n	a9, a8, 0
	l32i.n	a8, a1, 28
	and	a10, a3, a8
	l32i.n	a8, a1, 32
	callx8	a8
	mov.n	a12, a10
	mov.n	a13, a11
	l32r	a11, .LCPI149_23
	l32r	a10, .LCPI149_24
	s32i.n	a6, a1, 56
	l32i.n	a8, a1, 36
	ssl	a8
	sll	a8, a5
	l32i.n	a9, a1, 24
	and	a8, a8, a9
	beqz	a8, .LBB149_137
	l32i.n	a11, a1, 16
	mov.n	a10, a11
.LBB149_137:
	l32i.n	a8, a1, 20
	callx8	a8
	mov.n	a5, a10
	mov.n	a6, a11
	movi.n	a2, 0
	l32r	a8, .LCPI149_44
	l32i.n	a10, a1, 56
	mov.n	a11, a4
	mov.n	a12, a2
	mov.n	a13, a2
	mov.n	a14, a5
	mov.n	a15, a6
	callx8	a8
	bnez	a10, .LBB149_141
	l32r	a8, .LCPI149_45
	mov.n	a10, a5
	mov.n	a11, a6
	mov.n	a12, a2
	mov.n	a13, a2
	callx8	a8
	bge	a2, a10, .LBB149_139
	j	.LBB149_132
.LBB149_139:
	addi	a10, a1, 60
	l32r	a8, .LCPI149_46
	l32i.n	a6, a1, 56
	mov.n	a11, a6
	mov.n	a12, a4
	callx8	a8
	l32i.n	a8, a1, 60
	l32i.n	a5, a1, 44
	bnez	a8, .LBB149_141
	l32i	a11, a1, 64
	l32r	a8, .LCPI149_47
	mov.n	a10, a6
	callx8	a8
	l32i.n	a2, a1, 40
	mov.n	a11, a7
	beqz	a10, .LBB149_133
.LBB149_141:
	movi.n	a8, 6
	l32i.n	a2, a1, 8
	s8i	a8, a2, 1
	movi.n	a11, 1
	s8i	a11, a2, 0
	retw.n
.LBB149_142:
	l32i.n	a8, a1, 36
	bltui	a8, 4, .LBB149_147
	l32r	a8, .LCPI149_10
	l32i.n	a9, a1, 52
	and	a8, a9, a8
	bnez	a8, .LBB149_147
	l32r	a8, .LCPI149_39
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	bnei	a8, 1, .LBB149_147
	l32r	a8, .LCPI149_49
	add.n	a8, a2, a8
	l8ui	a9, a8, 0
	movi.n	a8, 1
	and	a9, a9, a8
	bnez	a9, .LBB149_147
	l32r	a9, .LCPI149_50
	add.n	a9, a2, a9
	s8i	a8, a9, 0
	l32r	a9, .LCPI149_49
	add.n	a9, a2, a9
	s8i	a8, a9, 0
.LBB149_147:
	mov.n	a8, a2
	l32i.n	a2, a1, 8
	s32i.n	a8, a2, 4
	movi.n	a11, 0
	s8i	a11, a2, 0
	retw.n
.LBB149_148:
	movi.n	a10, 5
	l32r	a12, .LCPI149_1
	l32r	a8, .LCPI149_2
	mov.n	a11, a10
	callx8	a8
.Lfunc_end149:
	.size	_RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor10initialize, .Lfunc_end149-_RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor10initialize
	.section	.rodata._RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor10initialize,"a",@progbits
	.p2align	2, 0x0
.LJTI149_0:
	.word	.LBB149_114
	.word	.LBB149_110
	.word	.LBB149_113
	.word	.LBB149_110
	.word	.LBB149_112
	.word	.LBB149_110
	.word	.LBB149_112

	.literal_position
	.literal .LCPI150_0, 21565
	.literal .LCPI150_1, 21537
	.literal .LCPI150_2, 21536
	.literal .LCPI150_3, 21566
	.literal .LCPI150_4, 21567
	.literal .LCPI150_5, 21556
	.literal .LCPI150_6, 21544
	.literal .LCPI150_7, _RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor12end_job_step
	.literal .LCPI150_8, 21548
	.literal .LCPI150_9, memcpy
	.literal .LCPI150_10, .Lanon.666d57d7a9e5414bb3373626d290350f.200
	.literal .LCPI150_11, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI150_12, .Lanon.666d57d7a9e5414bb3373626d290350f.199
	.literal .LCPI150_13, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI150_14, .Lanon.666d57d7a9e5414bb3373626d290350f.161
	.literal .LCPI150_15, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI150_16, .Lanon.666d57d7a9e5414bb3373626d290350f.168
	.literal .LCPI150_17, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI150_18, 21568
	.literal .LCPI150_19, 1069128089
	.literal .LCPI150_20, -1717986918
	.literal .LCPI150_21, .LJTI150_0
	.literal .LCPI150_22, 1069757235
	.literal .LCPI150_23, 858993459
	.literal .LCPI150_24, 1070176665
	.literal .LCPI150_25, __adddf3
	.literal .LCPI150_26, __ledf2
	.literal .LCPI150_27, 1072693248
	.literal .LCPI150_28, __divdf3
	.literal .LCPI150_29, __ltdf2
	.literal .LCPI150_30, __gtdf2
	.literal .LCPI150_31, __subdf3
	.literal .LCPI150_32, __subdf3
	.literal .LCPI150_33, __muldf3
	.literal .LCPI150_34, __adddf3
	.literal .LCPI150_35, -1074790400
	.literal .LCPI150_36, __gedf2
	.literal .LCPI150_37, .Lanon.666d57d7a9e5414bb3373626d290350f.155
	.literal .LCPI150_38, _RNvNtNtCsl0oeNk2RCTH_4core5slice5index16slice_index_fail
	.literal .LCPI150_39, memmove
	.literal .LCPI150_40, _RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor8resolved
	.literal .LCPI150_41, .Lanon.666d57d7a9e5414bb3373626d290350f.198
	.literal .LCPI150_42, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI150_43, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI150_44, .Lanon.666d57d7a9e5414bb3373626d290350f.162
	.literal .LCPI150_45, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI150_46, __subdf3
	.literal .LCPI150_47, __ledf2
	.literal .LCPI150_48, _RNvNtNtCsl0oeNk2RCTH_4core5slice5index16slice_index_fail
	.literal .LCPI150_49, memmove
	.literal .LCPI150_50, _RNvMs1_NtNtCsjJ35ykBksse_12wanted_round17line_presentation6engineNtB5_6Shader7prepare
	.literal .LCPI150_51, memcpy
	.literal .LCPI150_52, memcpy
	.literal .LCPI150_53, memcpy
	.literal .LCPI150_54, memcpy
	.literal .LCPI150_55, memcpy
	.literal .LCPI150_56, .Lanon.666d57d7a9e5414bb3373626d290350f.197
	.literal .LCPI150_57, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI150_58, _RNvMs1_NtNtCsjJ35ykBksse_12wanted_round17line_presentation6engineNtB5_6Shader11next_cancel
	.literal .LCPI150_59, memcpy
	.literal .LCPI150_60, memcpy
	.literal .LCPI150_61, _RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor8resolved
	.literal .LCPI150_62, _RNvMs1_NtNtCsjJ35ykBksse_12wanted_round17line_presentation6engineNtB5_6Shader14finish_prepare
	.literal .LCPI150_63, memcpy
	.literal .LCPI150_64, memmove
	.literal .LCPI150_65, 21528
	.literal .LCPI150_66, .Lanon.666d57d7a9e5414bb3373626d290350f.348
	.literal .LCPI150_67, _RNvNtNtCsl0oeNk2RCTH_4core5slice5index16slice_index_fail
	.section	.rodata._RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor10initialize,"a",@progbits
	.section	.text._RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor10next_event,"ax",@progbits
	.global	_RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor10next_event
	.p2align	2
	.type	_RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor10next_event,@function
_RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor10next_event:
	entry	a1, 544
	mov.n	a7, a2
	l32r	a8, .LCPI150_0
	add.n	a8, a7, a8
	l8ui	a8, a8, 0
	beqz	a8, .LBB150_2
.LBB150_1:
	l32r	a8, .LCPI150_0
	add.n	a8, a7, a8
	movi.n	a3, 0
	s8i	a3, a8, 0
	mov.n	a2, a3
	retw.n
.LBB150_2:
	movi.n	a5, 0
	l32r	a8, .LCPI150_1
	add.n	a8, a7, a8
	s32i	a8, a1, 80
	l32r	a8, .LCPI150_2
	add.n	a8, a7, a8
	s32i	a8, a1, 76
	movi	a8, 888
	add.n	a8, a7, a8
	s32i.n	a8, a1, 60
	movi	a8, 881
	add.n	a8, a7, a8
	s32i	a8, a1, 104
	movi	a8, 788
	add.n	a8, a7, a8
	s32i	a8, a1, 100
	movi	a8, 268
	add.n	a8, a1, a8
	addi	a8, a8, 0
	addi.n	a8, a8, 2
	s32i.n	a8, a1, 44
	movi	a8, 346
	add.n	a8, a1, a8
	addi	a8, a8, 0
	addi.n	a8, a8, 2
	s32i.n	a8, a1, 40
	movi	a8, 424
	add.n	a8, a1, a8
	addi	a8, a8, 0
	addi.n	a8, a8, 4
	s32i.n	a8, a1, 36
	movi.n	a2, 1
	movi.n	a8, 9
	s32i	a8, a1, 84
	l32r	a8, .LCPI150_64
	s32i	a8, a1, 72
	movi.n	a8, -1
	s32i	a8, a1, 88
	s32i.n	a5, a1, 56
	s32i.n	a2, a1, 52
	j	.LBB150_6
.LBB150_3:
	l32r	a8, .LCPI150_6
	add.n	a8, a7, a8
	l32i.n	a8, a8, 0
	beqz	a8, .LBB150_9
	l32r	a8, .LCPI150_7
	mov.n	a10, a7
	callx8	a8
	mov.n	a3, a10
	movi	a8, 255
	and	a9, a3, a8
	beq	a9, a8, .LBB150_5
	j	.LBB150_153
.LBB150_5:
	l32r	a8, .LCPI150_0
	add.n	a8, a7, a8
	l8ui	a8, a8, 0
	bnez	a8, .LBB150_1
.LBB150_6:
	l32r	a8, .LCPI150_3
	add.n	a8, a7, a8
	l8ui	a8, a8, 0
	beqz	a8, .LBB150_7
	j	.LBB150_152
.LBB150_7:
	l32r	a8, .LCPI150_4
	add.n	a8, a7, a8
	l8ui	a8, a8, 0
	beqz	a8, .LBB150_3
	l32r	a8, .LCPI150_5
	add.n	a8, a7, a8
	s8i	a2, a8, 0
	l32r	a8, .LCPI150_4
	add.n	a8, a7, a8
	s8i	a5, a8, 0
	j	.LBB150_3
.LBB150_9:
	l32r	a8, .LCPI150_5
	add.n	a8, a7, a8
	l8ui	a8, a8, 0
	bnei	a8, 1, .LBB150_13
	l32r	a8, .LCPI150_8
	add.n	a8, a7, a8
	l32i.n	a11, a8, 0
	beqz	a11, .LBB150_13
	l32i	a8, a1, 84
	bltu	a11, a8, .LBB150_12
	j	.LBB150_158
.LBB150_12:
	l32i	a10, a1, 76
	l8ui	a6, a10, 0
	addi.n	a12, a11, -1
	l32i	a11, a1, 80
	l32i	a8, a1, 72
	callx8	a8
	l32r	a8, .LCPI150_6
	add.n	a8, a7, a8
	s32i.n	a2, a8, 0
	l32r	a8, .LCPI150_65
	add.n	a8, a7, a8
	s8i	a6, a8, 0
	l32r	a8, .LCPI150_8
	add.n	a8, a7, a8
	l32i.n	a9, a8, 0
	addi.n	a9, a9, -1
	s32i.n	a9, a8, 0
	j	.LBB150_5
.LBB150_13:
	l32i	a6, a7, 784
	l32i	a8, a1, 88
	s32i	a8, a7, 784
	movi.n	a3, 2
	bnei	a6, -1, .LBB150_14
	j	.LBB150_154
.LBB150_14:
	s32i.n	a3, a1, 48
	movi	a8, 880
	add.n	a8, a7, a8
	s32i	a8, a1, 92
	l8ui	a3, a8, 0
	l32i	a8, a7, 868
	s32i	a8, a1, 64
	l32i	a8, a7, 864
	s32i	a8, a1, 68
	l32i	a8, a7, 876
	s32i	a8, a1, 96
	l32i	a4, a7, 872
	addi	a10, a1, 116
	movi.n	a12, 76
	l32r	a8, .LCPI150_9
	l32i	a5, a1, 100
	mov.n	a11, a5
	callx8	a8
	l32i	a10, a1, 104
	l8ui	a8, a10, 6
	s8i	a8, a1, 114
	l8ui	a8, a10, 4
	l8ui	a9, a10, 5
	_slli	a9, a9, 8
	or	a8, a9, a8
	s16i	a8, a1, 112
	l8ui	a8, a10, 0
	l8ui	a9, a10, 1
	_slli	a9, a9, 8
	or	a8, a9, a8
	l8ui	a9, a10, 2
	_slli	a9, a9, 16
	l8ui	a10, a10, 3
	_slli	a10, a10, 24
	or	a9, a10, a9
	or	a8, a9, a8
	s32i	a8, a1, 108
	movi.n	a9, 1
	and	a8, a6, a9
	beqz	a8, .LBB150_18
	s32i.n	a3, a1, 48
	movi	a8, 192
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi.n	a12, 76
	l32r	a8, .LCPI150_55
	mov.n	a11, a5
	callx8	a8
	movi.n	a8, 60
	mov.n	a6, a4
	bltu	a6, a8, .LBB150_16
	j	.LBB150_165
.LBB150_16:
	movi	a8, 344
	mull	a8, a6, a8
	l32i.n	a9, a1, 60
	add.n	a3, a9, a8
	movi	a8, 424
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi	a8, 192
	add.n	a8, a1, a8
	addi	a12, a8, 0
	l32r	a8, .LCPI150_58
	mov.n	a11, a3
	callx8	a8
	movi	a4, 255
	movi	a8, 438
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	bne	a8, a4, .LBB150_17
	j	.LBB150_22
.LBB150_17:
	movi	a8, 436
	add.n	a8, a1, a8
	l8ui	a2, a8, 0
	addi	a10, a1, 116
	movi	a8, 192
	add.n	a8, a1, a8
	addi	a5, a8, 0
	mov.n	a3, a6
	movi.n	a6, 76
	l32r	a8, .LCPI150_59
	mov.n	a11, a5
	mov.n	a12, a6
	callx8	a8
	movi.n	a8, 1
	s32i.n	a8, a1, 32
	s32i	a8, a7, 784
	l32r	a8, .LCPI150_60
	l32i	a10, a1, 100
	mov.n	a11, a5
	mov.n	a12, a6
	callx8	a8
	l32i	a8, a1, 92
	l32i.n	a9, a1, 48
	s8i	a9, a8, 0
	l32i	a8, a1, 96
	s32i	a8, a7, 876
	s32i	a3, a7, 872
	l32i	a8, a1, 64
	s32i	a8, a7, 868
	l32i	a8, a1, 68
	s32i	a8, a7, 864
	l8ui	a8, a1, 113
	l32i	a9, a1, 104
	s8i	a8, a9, 5
	l8ui	a8, a1, 112
	s8i	a8, a9, 4
	l8ui	a8, a1, 111
	s8i	a8, a9, 3
	l8ui	a8, a1, 110
	s8i	a8, a9, 2
	l8ui	a8, a1, 109
	s8i	a8, a9, 1
	l8ui	a8, a1, 108
	s8i	a8, a9, 0
	l8ui	a8, a1, 114
	s8i	a8, a9, 6
	l32r	a8, .LCPI150_61
	mov.n	a10, a7
	mov.n	a11, a2
	callx8	a8
	mov.n	a3, a10
	and	a8, a3, a4
	l32i.n	a2, a1, 52
	l32i.n	a5, a1, 56
	bne	a8, a4, .LBB150_174
	j	.LBB150_5
.LBB150_174:
	j	.LBB150_157
.LBB150_18:
	mov.n	a6, a4
	beqi	a3, 1, .LBB150_19
	j	.LBB150_26
.LBB150_19:
	mov.n	a4, a2
	movi.n	a8, 60
	l32i	a10, a1, 96
	bltu	a6, a8, .LBB150_20
	j	.LBB150_166
.LBB150_20:
	movi	a8, 344
	mull	a6, a6, a8
	l32i.n	a8, a1, 60
	add.n	a5, a8, a6
	movi	a8, 339
	add.n	a2, a5, a8
	l8ui	a8, a2, 0
	bgeu	a10, a8, .LBB150_21
	j	.LBB150_35
.LBB150_21:
	movi.n	a8, 0
	s32i	a8, a7, 784
	movi.n	a8, 2
	l32i	a9, a1, 92
	s8i	a8, a9, 0
	mov.n	a2, a4
	j	.LBB150_25
.LBB150_22:
	l32i	a11, a1, 192
	l32r	a8, .LCPI150_62
	mov.n	a10, a3
	callx8	a8
	bnez	a10, .LBB150_151
	movi.n	a8, 0
	s32i	a8, a7, 784
	addi	a11, a1, 116
	movi.n	a12, 76
	l32r	a8, .LCPI150_63
	l32i	a10, a1, 100
	callx8	a8
	l32i	a8, a1, 92
	l32i.n	a9, a1, 48
	s8i	a9, a8, 0
	l32i	a8, a1, 96
	s32i	a8, a7, 876
	s32i	a6, a7, 872
.LBB150_24:
	l32i	a8, a1, 64
	s32i	a8, a7, 868
	l32i	a8, a1, 68
	s32i	a8, a7, 864
	l8ui	a8, a1, 113
	l32i	a9, a1, 104
	s8i	a8, a9, 5
	l8ui	a8, a1, 112
	s8i	a8, a9, 4
	l8ui	a8, a1, 111
	s8i	a8, a9, 3
	l8ui	a8, a1, 110
	s8i	a8, a9, 2
	l8ui	a8, a1, 109
	s8i	a8, a9, 1
	l8ui	a8, a1, 108
	s8i	a8, a9, 0
	l8ui	a8, a1, 114
	s8i	a8, a9, 6
	l32i.n	a2, a1, 52
.LBB150_25:
	l32i.n	a5, a1, 56
	j	.LBB150_5
.LBB150_26:
	movi.n	a8, 60
	l32i	a13, a1, 96
	mov.n	a5, a6
	bnez	a3, .LBB150_155
	bltu	a5, a8, .LBB150_28
	j	.LBB150_167
.LBB150_28:
	movi	a8, 344
	mull	a15, a5, a8
	l32i.n	a8, a1, 60
	add.n	a12, a8, a15
	movi	a8, 321
	add.n	a14, a12, a8
	l8ui	a8, a14, 0
	bltu	a13, a8, .LBB150_29
	j	.LBB150_39
.LBB150_29:
	movi.n	a8, 16
	bgeu	a8, a13, .LBB150_30
	j	.LBB150_171
.LBB150_30:
	movi	a9, 304
	add.n	a9, a12, a9
	movi.n	a11, 17
	add.n	a9, a9, a13
	l8ui	a10, a9, 0
	bltu	a10, a11, .LBB150_31
	j	.LBB150_172
.LBB150_31:
	_slli	a9, a10, 4
	add.n	a9, a12, a9
	l32i.n	a11, a9, 8
	movi.n	a9, 1
	movi.n	a3, 6
	beqz	a11, .LBB150_161
	s32i.n	a9, a1, 12
	l32i.n	a9, a12, 8
	movi.n	a5, 0
	s32i.n	a5, a1, 48
	s32i.n	a12, a1, 32
	s32i.n	a14, a1, 20
	s32i.n	a11, a1, 24
	s32i.n	a15, a1, 16
	bne	a9, a11, .LBB150_33
	j	.LBB150_75
.LBB150_33:
	l32i.n	a9, a12, 24
	beq	a9, a11, .LBB150_34
	j	.LBB150_48
.LBB150_34:
	movi.n	a5, 1
	j	.LBB150_75
.LBB150_35:
	movi.n	a11, 16
	bgeu	a11, a10, .LBB150_36
	j	.LBB150_169
.LBB150_36:
	movi	a8, 322
	add.n	a8, a5, a8
	add.n	a8, a8, a10
	l8ui	a10, a8, 0
	movi.n	a8, 17
	bltu	a10, a8, .LBB150_37
	j	.LBB150_170
.LBB150_37:
	l32r	a8, .LCPI150_18
	add.n	a8, a7, a8
	l8ui	a8, a8, 0
	l32r	a12, .LCPI150_19
	l32r	a13, .LCPI150_20
	l32r	a9, .LCPI150_21
	addx4	a8, a8, a9
	l32i.n	a8, a8, 0
	jx	a8
.LBB150_38:
	movi.n	a13, 0
	mov.n	a12, a13
	j	.LBB150_42
.LBB150_39:
	movi.n	a2, 0
	mov.n	a6, a2
	mov.n	a4, a9
	j	.LBB150_86
.LBB150_40:
	l32r	a12, .LCPI150_22
	l32r	a13, .LCPI150_23
	j	.LBB150_42
.LBB150_41:
	l32r	a12, .LCPI150_24
	l32r	a13, .LCPI150_20
.LBB150_42:
	_slli	a8, a10, 4
	add.n	a8, a5, a8
	l32i.n	a8, a8, 8
	movi.n	a10, 1
	movi.n	a3, 6
	beqz	a8, .LBB150_160
	l32i.n	a9, a5, 8
	s32i.n	a10, a1, 20
	s32i.n	a12, a1, 48
	s32i.n	a13, a1, 32
	bne	a9, a8, .LBB150_45
	movi.n	a10, 0
	j	.LBB150_115
.LBB150_45:
	l32i.n	a9, a5, 24
	bne	a9, a8, .LBB150_46
	j	.LBB150_115
.LBB150_46:
	l32i.n	a9, a5, 40
	bne	a9, a8, .LBB150_50
	movi.n	a10, 2
	j	.LBB150_115
.LBB150_48:
	l32i.n	a9, a12, 40
	bne	a9, a11, .LBB150_52
	movi.n	a5, 2
	j	.LBB150_75
.LBB150_50:
	l32i.n	a9, a5, 56
	bne	a9, a8, .LBB150_54
	movi.n	a10, 3
	j	.LBB150_115
.LBB150_52:
	l32i.n	a9, a12, 56
	bne	a9, a11, .LBB150_56
	movi.n	a5, 3
	j	.LBB150_75
.LBB150_54:
	l32i	a9, a5, 72
	bne	a9, a8, .LBB150_58
	movi.n	a10, 4
	j	.LBB150_115
.LBB150_56:
	l32i	a9, a12, 72
	bne	a9, a11, .LBB150_60
	movi.n	a5, 4
	j	.LBB150_75
.LBB150_58:
	l32i	a9, a5, 88
	bne	a9, a8, .LBB150_62
	movi.n	a10, 5
	j	.LBB150_115
.LBB150_60:
	l32i	a9, a12, 88
	bne	a9, a11, .LBB150_64
	movi.n	a5, 5
	j	.LBB150_75
.LBB150_62:
	l32i	a9, a5, 104
	bne	a9, a8, .LBB150_66
	movi.n	a10, 6
	j	.LBB150_115
.LBB150_64:
	l32i	a9, a12, 104
	bne	a9, a11, .LBB150_68
	movi.n	a5, 6
	j	.LBB150_75
.LBB150_66:
	l32i	a9, a5, 120
	bne	a9, a8, .LBB150_70
	movi.n	a10, 7
	j	.LBB150_115
.LBB150_68:
	mov.n	a14, a3
	l32i	a9, a12, 120
	bne	a9, a11, .LBB150_72
	movi.n	a5, 7
	j	.LBB150_74
.LBB150_70:
	l32i	a9, a5, 136
	beq	a9, a8, .LBB150_71
	j	.LBB150_87
.LBB150_71:
	movi.n	a10, 8
	j	.LBB150_115
.LBB150_72:
	l32i.n	a9, a1, 32
	l32i	a9, a9, 136
	l32i.n	a11, a1, 24
	beq	a9, a11, .LBB150_73
	j	.LBB150_89
.LBB150_73:
	movi.n	a5, 8
.LBB150_74:
	l32i	a13, a1, 96
	l32i.n	a12, a1, 32
	mov.n	a3, a14
.LBB150_75:
	addi.n	a8, a13, 1
	s32i	a8, a1, 96
	_slli	a8, a5, 4
	add.n	a4, a12, a8
	l32i.n	a10, a4, 0
	l32i.n	a11, a4, 4
	l32r	a8, .LCPI150_46
	l32i	a12, a1, 68
	l32i	a13, a1, 64
	callx8	a8
	s32i.n	a10, a4, 0
	s32i.n	a11, a4, 4
	l32r	a8, .LCPI150_47
	l32i.n	a2, a1, 48
	mov.n	a12, a2
	mov.n	a13, a2
	callx8	a8
	bge	a2, a10, .LBB150_77
	mov.n	a4, a2
	j	.LBB150_85
.LBB150_77:
	movi.n	a8, 0
	s32i.n	a8, a4, 4
	s32i.n	a8, a4, 0
	l32i.n	a4, a1, 20
	l8ui	a11, a4, 0
	movi.n	a9, 18
	bltu	a11, a9, .LBB150_78
	j	.LBB150_164
.LBB150_78:
	beqz	a11, .LBB150_83
	l32i.n	a9, a1, 16
	add.n	a9, a7, a9
.LBB150_80:
	add.n	a13, a9, a8
	movi	a10, 1192
	add.n	a10, a13, a10
	l8ui	a12, a10, 0
	beq	a12, a5, .LBB150_82
	addi.n	a8, a8, 1
	bne	a11, a8, .LBB150_80
	j	.LBB150_83
.LBB150_82:
	l32i	a9, a1, 88
	xor	a8, a8, a9
	add.n	a12, a8, a11
	movi	a8, 1193
	add.n	a11, a13, a8
	l32r	a8, .LCPI150_49
	callx8	a8
	l8ui	a8, a4, 0
	addi.n	a8, a8, -1
	s8i	a8, a4, 0
.LBB150_83:
	movi	a8, 424
	add.n	a8, a1, a8
	addi	a10, a8, 0
	l32r	a8, .LCPI150_50
	l32i.n	a11, a1, 32
	l32i.n	a12, a1, 24
	callx8	a8
	l32i	a8, a1, 424
	bnei	a8, 1, .LBB150_84
	j	.LBB150_162
.LBB150_84:
	movi.n	a5, 76
	l32r	a8, .LCPI150_51
	l32i.n	a3, a1, 40
	mov.n	a10, a3
	l32i.n	a11, a1, 36
	mov.n	a12, a5
	callx8	a8
	l32r	a8, .LCPI150_52
	l32i.n	a4, a1, 44
	mov.n	a10, a4
	mov.n	a11, a3
	mov.n	a12, a5
	callx8	a8
	addi	a10, a1, 116
	l32r	a8, .LCPI150_53
	mov.n	a11, a4
	mov.n	a12, a5
	callx8	a8
	movi.n	a4, 0
	movi.n	a2, 1
.LBB150_85:
	mov.n	a5, a6
	l32i	a6, a1, 96
.LBB150_86:
	s32i	a2, a7, 784
	addi	a11, a1, 116
	movi.n	a12, 76
	l32r	a8, .LCPI150_54
	l32i	a10, a1, 100
	callx8	a8
	l32i	a8, a1, 92
	s8i	a4, a8, 0
	s32i	a6, a7, 876
	s32i	a5, a7, 872
	j	.LBB150_24
.LBB150_87:
	l32i	a9, a5, 152
	bne	a9, a8, .LBB150_92
	movi.n	a10, 9
	j	.LBB150_115
.LBB150_89:
	l32i.n	a12, a1, 32
	l32i	a9, a12, 152
	l32i	a5, a1, 84
	l32i	a13, a1, 96
	l32i.n	a11, a1, 24
	mov.n	a3, a14
	bne	a9, a11, .LBB150_90
	j	.LBB150_75
.LBB150_90:
	l32i	a9, a12, 168
	bne	a9, a11, .LBB150_96
	movi.n	a5, 10
	j	.LBB150_74
.LBB150_92:
	l32i	a9, a5, 168
	bne	a9, a8, .LBB150_94
	movi.n	a10, 10
	j	.LBB150_115
.LBB150_94:
	l32i	a9, a5, 184
	bne	a9, a8, .LBB150_98
	movi.n	a10, 11
	j	.LBB150_115
.LBB150_96:
	l32i.n	a9, a1, 32
	l32i	a9, a9, 184
	l32i.n	a11, a1, 24
	bne	a9, a11, .LBB150_100
	movi.n	a5, 11
	j	.LBB150_74
.LBB150_98:
	l32i	a9, a5, 200
	bne	a9, a8, .LBB150_102
	movi.n	a10, 12
	j	.LBB150_115
.LBB150_100:
	l32i.n	a9, a1, 32
	l32i	a9, a9, 200
	l32i.n	a11, a1, 24
	bne	a9, a11, .LBB150_104
	movi.n	a5, 12
	j	.LBB150_74
.LBB150_102:
	l32i	a9, a5, 216
	bne	a9, a8, .LBB150_106
	movi.n	a10, 13
	j	.LBB150_115
.LBB150_104:
	l32i.n	a9, a1, 32
	l32i	a9, a9, 216
	l32i.n	a11, a1, 24
	bne	a9, a11, .LBB150_108
	movi.n	a5, 13
	j	.LBB150_74
.LBB150_106:
	l32i	a9, a5, 232
	bne	a9, a8, .LBB150_110
	movi.n	a10, 14
	j	.LBB150_115
.LBB150_108:
	l32i.n	a9, a1, 32
	l32i	a9, a9, 232
	l32i.n	a11, a1, 24
	bne	a9, a11, .LBB150_112
	movi.n	a5, 14
	j	.LBB150_74
.LBB150_110:
	l32i	a9, a5, 248
	bne	a9, a8, .LBB150_114
	movi.n	a10, 15
	j	.LBB150_115
.LBB150_112:
	l32i.n	a9, a1, 32
	l32i	a9, a9, 248
	l32i.n	a11, a1, 24
	beq	a9, a11, .LBB150_113
	j	.LBB150_150
.LBB150_113:
	movi.n	a5, 15
	j	.LBB150_74
.LBB150_114:
	l32i	a9, a5, 264
	mov.n	a10, a11
	beq	a9, a8, .LBB150_115
	j	.LBB150_173
.LBB150_115:
	s32i.n	a10, a1, 24
	_slli	a8, a10, 4
	add.n	a8, a5, a8
	s32i	a8, a1, 92
	l32i.n	a12, a8, 0
	l32i.n	a13, a8, 4
	l32r	a8, .LCPI150_25
	l32i	a10, a1, 68
	l32i	a11, a1, 64
	callx8	a8
	l32i	a13, a1, 92
	s32i.n	a10, a13, 0
	s32i.n	a11, a13, 4
	l8ui	a8, a13, 14
	bnei	a8, 1, .LBB150_118
	l8ui	a8, a13, 13
	movi.n	a9, 1
	and	a9, a8, a9
	l32r	a11, .LCPI150_27
	movi.n	a12, 0
	bnez	a9, .LBB150_128
	mov.n	a10, a12
	j	.LBB150_136
.LBB150_118:
	s32i.n	a8, a1, 12
	s32i	a11, a1, 64
	s32i.n	a10, a1, 16
	movi.n	a12, 0
	l32r	a8, .LCPI150_26
	l32i.n	a10, a1, 32
	l32i.n	a11, a1, 48
	s32i	a12, a1, 68
	mov.n	a13, a12
	callx8	a8
	blti	a10, 1, .LBB150_129
	l32r	a8, .LCPI150_28
	l32i.n	a10, a1, 16
	l32i	a11, a1, 64
	l32i.n	a12, a1, 32
	l32i.n	a13, a1, 48
	callx8	a8
	movi.n	a12, 0
	s32i.n	a12, a1, 48
	l32r	a8, .LCPI150_29
	s32i	a10, a1, 64
	s32i	a11, a1, 68
	mov.n	a13, a12
	callx8	a8
	l32i.n	a12, a1, 48
	mov.n	a9, a12
	blt	a10, a12, .LBB150_121
	l32i	a9, a1, 64
.LBB150_121:
	mov.n	a11, a12
	blt	a10, a12, .LBB150_123
	l32i	a11, a1, 68
.LBB150_123:
	l32r	a13, .LCPI150_27
	l32r	a8, .LCPI150_30
	s32i	a9, a1, 68
	mov.n	a10, a9
	s32i	a11, a1, 64
	s32i.n	a13, a1, 32
	callx8	a8
	l32i.n	a8, a1, 48
	bge	a8, a10, .LBB150_125
	l32i.n	a9, a1, 32
	s32i	a9, a1, 64
.LBB150_125:
	l32i	a11, a1, 92
	l32i	a12, a1, 68
	bge	a8, a10, .LBB150_127
	mov.n	a12, a8
.LBB150_127:
	l32i	a13, a1, 64
	j	.LBB150_130
.LBB150_128:
	addi.n	a8, a13, 13
	s32i.n	a8, a1, 32
	j	.LBB150_134
.LBB150_129:
	l32r	a13, .LCPI150_27
	l32i	a11, a1, 92
	l32i	a12, a1, 68
.LBB150_130:
	l8ui	a8, a11, 13
	movi.n	a9, 1
	and	a9, a8, a9
	bnez	a9, .LBB150_132
	mov.n	a10, a12
	mov.n	a11, a13
	j	.LBB150_136
.LBB150_132:
	addi.n	a8, a11, 13
	l32i.n	a9, a1, 12
	s32i.n	a8, a1, 32
	beqz	a9, .LBB150_149
	mov.n	a11, a13
.LBB150_134:
	s32i.n	a12, a1, 8
	s32i.n	a11, a1, 48
	movi.n	a10, 0
	l32r	a11, .LCPI150_27
	l32r	a8, .LCPI150_32
	l32i.n	a13, a1, 48
	callx8	a8
	s32i	a10, a1, 68
	l32i.n	a10, a1, 8
	s32i	a11, a1, 64
	l32i.n	a11, a1, 48
	s32i.n	a10, a1, 16
	s32i.n	a11, a1, 12
.LBB150_135:
	movi.n	a12, 0
	l32r	a8, .LCPI150_33
	mov.n	a13, a12
	callx8	a8
	mov.n	a12, a10
	mov.n	a13, a11
	l32r	a8, .LCPI150_34
	l32i	a10, a1, 68
	l32i	a11, a1, 64
	callx8	a8
	s32i	a11, a5, 276
	s32i	a10, a5, 272
	l32i.n	a8, a1, 32
	l8ui	a8, a8, 0
	l32i.n	a10, a1, 16
	l32i.n	a11, a1, 12
.LBB150_136:
	movi.n	a9, 2
	and	a8, a8, a9
	beqz	a8, .LBB150_138
	l32r	a8, .LCPI150_35
	s32i	a8, a5, 284
	movi.n	a8, 0
	s32i	a8, a5, 280
.LBB150_138:
	movi.n	a5, 0
	l32r	a13, .LCPI150_27
	l32r	a8, .LCPI150_36
	mov.n	a12, a5
	callx8	a8
	movi	a11, 255
	mov.n	a12, a11
	l32i.n	a13, a1, 28
	bltz	a10, .LBB150_146
	s32i	a11, a1, 68
	l8ui	a11, a2, 0
	movi.n	a8, 18
	bltu	a11, a8, .LBB150_140
	j	.LBB150_163
.LBB150_140:
	l32i	a15, a1, 92
	l8ui	a8, a15, 14
	s32i	a8, a1, 64
	l8ui	a13, a15, 12
	l32i.n	a14, a1, 24
	beqz	a11, .LBB150_145
	add.n	a8, a7, a6
.LBB150_142:
	add.n	a9, a8, a5
	movi	a10, 1210
	add.n	a10, a9, a10
	l8ui	a12, a10, 0
	beq	a12, a14, .LBB150_144
	addi.n	a5, a5, 1
	bne	a11, a5, .LBB150_142
	j	.LBB150_145
.LBB150_144:
	l32i	a8, a1, 88
	xor	a8, a5, a8
	add.n	a12, a8, a11
	movi	a8, 1211
	add.n	a11, a9, a8
	l32r	a8, .LCPI150_39
	mov.n	a6, a13
	callx8	a8
	l32i	a15, a1, 92
	mov.n	a13, a6
	l8ui	a8, a2, 0
	addi.n	a8, a8, -1
	s8i	a8, a2, 0
.LBB150_145:
	movi.n	a8, 0
	s32i.n	a8, a15, 12
	s32i.n	a8, a15, 8
	s32i.n	a8, a15, 4
	s32i.n	a8, a15, 0
	movi	a8, 255
	l32i	a12, a1, 64
	and	a8, a12, a8
	movi	a9, 254
	l32i	a11, a1, 68
	bne	a8, a9, .LBB150_146
	j	.LBB150_159
.LBB150_146:
	l32i	a8, a1, 96
	addi.n	a8, a8, 1
	s32i	a8, a7, 876
	movi.n	a8, 0
	s32i	a8, a7, 784
	and	a8, a12, a11
	s32i.n	a13, a1, 28
	beq	a8, a11, .LBB150_148
	l32r	a8, .LCPI150_40
	mov.n	a10, a7
	mov.n	a11, a13
	callx8	a8
	mov.n	a3, a10
	movi	a8, 255
	and	a9, a3, a8
	mov.n	a2, a4
	l32i.n	a5, a1, 56
	bne	a9, a8, .LBB150_175
	j	.LBB150_5
.LBB150_175:
	j	.LBB150_159
.LBB150_148:
	mov.n	a2, a4
	j	.LBB150_25
.LBB150_149:
	movi.n	a10, 0
	l32r	a11, .LCPI150_27
	l32r	a8, .LCPI150_31
	s32i	a12, a1, 68
	s32i	a13, a1, 64
	callx8	a8
	l32i	a8, a1, 68
	s32i.n	a8, a1, 16
	l32i	a8, a1, 64
	s32i.n	a8, a1, 12
	j	.LBB150_135
.LBB150_150:
	l32i.n	a12, a1, 32
	l32i	a9, a12, 264
	mov.n	a5, a8
	l32i	a13, a1, 96
	l32i.n	a8, a1, 24
	mov.n	a3, a14
	bne	a9, a8, .LBB150_151
	j	.LBB150_75
.LBB150_151:
	movi.n	a2, 1
	movi.n	a3, 6
	retw.n
.LBB150_152:
	l32r	a8, .LCPI150_3
	add.n	a8, a7, a8
	movi.n	a2, 0
	s8i	a2, a8, 0
	movi.n	a3, 1
.LBB150_153:
	retw.n
.LBB150_154:
	mov.n	a2, a5
	retw.n
.LBB150_155:
	bltu	a5, a8, .LBB150_156
	j	.LBB150_168
.LBB150_156:
	movi	a8, 344
	mull	a8, a5, a8
	l32i.n	a9, a1, 60
	add.n	a8, a9, a8
	l32i	a9, a8, 284
	s32i	a9, a8, 300
	l32i	a9, a8, 280
	s32i	a9, a8, 296
	l32i	a9, a8, 276
	s32i	a9, a8, 292
	l32i	a9, a8, 272
	s32i	a9, a8, 288
	l32i.n	a2, a1, 56
	l32i.n	a3, a1, 48
	retw.n
.LBB150_157:
	l32i.n	a2, a1, 32
	retw.n
.LBB150_158:
	movi.n	a10, 0
	movi.n	a12, 8
	l32r	a13, .LCPI150_66
	l32r	a8, .LCPI150_67
	callx8	a8
.LBB150_159:
	l32i.n	a2, a1, 20
	retw.n
.LBB150_160:
	mov.n	a2, a10
	retw.n
.LBB150_161:
	mov.n	a2, a9
	retw.n
.LBB150_162:
	l32i.n	a2, a1, 12
	retw.n
.LBB150_163:
	movi.n	a10, 0
	movi.n	a12, 17
	l32r	a13, .LCPI150_37
	l32r	a8, .LCPI150_38
	callx8	a8
.LBB150_164:
	movi.n	a10, 0
	movi.n	a12, 17
	l32r	a13, .LCPI150_37
	l32r	a8, .LCPI150_48
	callx8	a8
.LBB150_165:
	movi.n	a11, 60
	l32r	a12, .LCPI150_56
	l32r	a8, .LCPI150_57
	mov.n	a10, a6
	callx8	a8
.LBB150_166:
	movi.n	a11, 60
	l32r	a12, .LCPI150_12
	l32r	a8, .LCPI150_13
	mov.n	a10, a6
	callx8	a8
.LBB150_167:
	movi.n	a11, 60
	l32r	a12, .LCPI150_41
	l32r	a8, .LCPI150_42
	mov.n	a10, a5
	callx8	a8
.LBB150_168:
	movi.n	a11, 60
	l32r	a12, .LCPI150_10
	l32r	a8, .LCPI150_11
	mov.n	a10, a5
	callx8	a8
.LBB150_169:
	movi.n	a11, 17
	l32r	a12, .LCPI150_14
	l32r	a8, .LCPI150_15
	callx8	a8
.LBB150_170:
	movi.n	a11, 17
	l32r	a12, .LCPI150_16
	l32r	a8, .LCPI150_17
	callx8	a8
.LBB150_171:
	movi.n	a11, 17
	l32r	a12, .LCPI150_14
	l32r	a8, .LCPI150_43
	mov.n	a10, a13
	callx8	a8
.LBB150_172:
	l32r	a12, .LCPI150_44
	l32r	a8, .LCPI150_45
	callx8	a8
.LBB150_173:
	movi.n	a2, 1
	retw.n
.Lfunc_end150:
	.size	_RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor10next_event, .Lfunc_end150-_RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor10next_event
	.section	.rodata._RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor10next_event,"a",@progbits
	.p2align	2, 0x0
.LJTI150_0:
	.word	.LBB150_42
	.word	.LBB150_38
	.word	.LBB150_41
	.word	.LBB150_38
	.word	.LBB150_40
	.word	.LBB150_38
	.word	.LBB150_40

	.literal_position
	.literal .LCPI151_0, _RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor13queue_removal
	.section	.rodata._RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor10next_event,"a",@progbits
	.section	.text._RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor11request_end,"ax",@progbits
	.global	_RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor11request_end
	.p2align	2
	.type	_RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor11request_end,@function
_RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor11request_end:
	entry	a1, 32
	mov.n	a10, a2
	movi.n	a11, 1
	l32r	a8, .LCPI151_0
	callx8	a8
	mov.n	a2, a10
	retw.n
.Lfunc_end151:
	.size	_RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor11request_end, .Lfunc_end151-_RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor11request_end

	.literal_position
	.literal .LCPI152_0, 21544
	.literal .LCPI152_1, .Lanon.666d57d7a9e5414bb3373626d290350f.201
	.literal .LCPI152_2, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI152_3, 21528
	.literal .LCPI152_4, .Lanon.666d57d7a9e5414bb3373626d290350f.202
	.literal .LCPI152_5, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI152_6, 21558
	.literal .LCPI152_7, memcpy
	.literal .LCPI152_8, 21562
	.literal .LCPI152_9, 65535
	.literal .LCPI152_10, __floatunsidf
	.literal .LCPI152_11, 21568
	.literal .LCPI152_12, 1069128089
	.literal .LCPI152_13, -1717986918
	.literal .LCPI152_14, __muldf3
	.literal .LCPI152_15, .Lanon.666d57d7a9e5414bb3373626d290350f.204
	.literal .LCPI152_16, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI152_17, .LJTI152_0
	.literal .LCPI152_18, 1069757235
	.literal .LCPI152_19, 858993459
	.literal .LCPI152_20, 1070176665
	.literal .LCPI152_21, __adddf3
	.literal .LCPI152_22, __gedf2
	.literal .LCPI152_23, __unorddf2
	.literal .LCPI152_24, _RNvMs1_NtNtCsjJ35ykBksse_12wanted_round17line_presentation6engineNtB5_6Shader3add
	.literal .LCPI152_25, __gtdf2
	.literal .LCPI152_26, _RNvMs1_NtNtCsjJ35ykBksse_12wanted_round17line_presentation6engineNtB5_6Shader7prepare
	.literal .LCPI152_27, memcpy
	.literal .LCPI152_28, memcpy
	.literal .LCPI152_29, memcpy
	.literal .LCPI152_30, _RNvMs1_NtNtCsjJ35ykBksse_12wanted_round17line_presentation6engineNtB5_6Shader8schedule
	.literal .LCPI152_31, memcpy
	.literal .LCPI152_32, 21645
	.literal .LCPI152_33, 21560
	.literal .LCPI152_34, 21566
	.literal .LCPI152_35, memcpy
	.literal .LCPI152_36, .Lanon.666d57d7a9e5414bb3373626d290350f.203
	.literal .LCPI152_37, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI152_38, _RNvMs1_NtNtCsjJ35ykBksse_12wanted_round17line_presentation6engineNtB5_6Shader11next_cancel
	.literal .LCPI152_39, memcpy
	.literal .LCPI152_40, _RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor8resolved
	.literal .LCPI152_41, _RNvMs1_NtNtCsjJ35ykBksse_12wanted_round17line_presentation6engineNtB5_6Shader14finish_prepare
	.literal .LCPI152_42, memcpy
	.section	.text._RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor11request_end,"ax",@progbits
	.section	.text._RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor12end_job_step,"ax",@progbits
	.p2align	2
	.type	_RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor12end_job_step,@function
_RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor12end_job_step:
	entry	a1, 448
	mov.n	a5, a2
	l32r	a8, .LCPI152_0
	add.n	a8, a5, a8
	l32i.n	a8, a8, 0
	addi.n	a10, a8, -1
	movi.n	a11, 7
	bgeu	a11, a10, .LBB152_1
	j	.LBB152_76
.LBB152_1:
	add.n	a8, a5, a10
	l32r	a9, .LCPI152_3
	add.n	a8, a8, a9
	l8ui	a13, a8, 0
	bltui	a13, 8, .LBB152_2
	j	.LBB152_77
.LBB152_2:
	movi	a8, 96
	mull	a8, a13, a8
	add.n	a8, a5, a8
	l8ui	a9, a8, 110
	addi	a3, a8, 16
	bnei	a9, 2, .LBB152_6
	l32r	a8, .LCPI152_0
	add.n	a8, a5, a8
	s32i.n	a10, a8, 0
	movi.n	a8, 0
	s8i	a8, a3, 91
	l8ui	a9, a3, 89
	movi	a2, 255
	beqz	a9, .LBB152_5
	l8ui	a9, a3, 92
	beqz	a9, .LBB152_21
.LBB152_5:
	retw.n
.LBB152_6:
	s32i	a13, a1, 64
	s32i	a11, a1, 68
	s32i	a9, a1, 88
	l32r	a8, .LCPI152_6
	add.n	a8, a5, a8
	movi.n	a7, 1
	s8i	a7, a8, 0
	l32i.n	a6, a3, 0
	addi.n	a4, a3, 4
	addi	a10, a1, 100
	movi.n	a12, 76
	l32r	a8, .LCPI152_7
	mov.n	a11, a4
	callx8	a8
	mov.n	a12, a7
	l32i	a11, a3, 80
	l32i	a7, a3, 84
	l8ui	a8, a3, 88
	s32i	a8, a1, 80
	l8ui	a8, a3, 89
	s32i	a8, a1, 76
	l8ui	a8, a3, 92
	s8i	a8, a1, 98
	l16ui	a8, a3, 90
	s16i	a8, a1, 96
	and	a8, a6, a12
	addi	a15, a3, 90
	l8ui	a9, a3, 95
	s32i	a9, a1, 84
	l8ui	a9, a3, 93
	s32i	a9, a1, 92
	movi.n	a2, 60
	s32i	a4, a1, 72
	beqz	a8, .LBB152_10
	s32i.n	a11, a1, 56
	s32i.n	a15, a1, 60
	movi	a8, 336
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi.n	a12, 76
	l32r	a8, .LCPI152_35
	mov.n	a11, a4
	callx8	a8
	bltu	a7, a2, .LBB152_8
	j	.LBB152_78
.LBB152_8:
	movi	a8, 344
	mull	a8, a7, a8
	add.n	a8, a5, a8
	movi	a9, 888
	add.n	a6, a8, a9
	movi	a8, 256
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi	a8, 336
	add.n	a8, a1, a8
	addi	a12, a8, 0
	l32r	a8, .LCPI152_38
	mov.n	a11, a6
	callx8	a8
	movi	a2, 255
	movi	a8, 270
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	bne	a8, a2, .LBB152_9
	j	.LBB152_22
.LBB152_9:
	movi	a8, 268
	add.n	a8, a1, a8
	l8ui	a6, a8, 0
	movi.n	a8, 1
	s32i.n	a8, a3, 0
	movi	a8, 336
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi.n	a12, 76
	l32r	a8, .LCPI152_39
	l32i	a10, a1, 72
	callx8	a8
	l32i	a8, a1, 76
	s8i	a8, a3, 89
	l32i	a8, a1, 80
	s8i	a8, a3, 88
	s32i	a7, a3, 84
	l32i.n	a8, a1, 56
	s32i	a8, a3, 80
	l16ui	a8, a1, 96
	l32i.n	a4, a1, 60
	s16i	a8, a4, 0
	l8ui	a8, a1, 98
	s8i	a8, a4, 2
	l32i	a8, a1, 92
	s8i	a8, a3, 93
	l32i	a8, a1, 88
	s8i	a8, a3, 94
	l32i	a8, a1, 84
	s8i	a8, a3, 95
	l32r	a8, .LCPI152_40
	mov.n	a10, a5
	mov.n	a11, a6
	callx8	a8
	mov.n	a2, a10
	retw.n
.LBB152_10:
	bltu	a7, a2, .LBB152_12
	movi.n	a12, 0
.LBB152_12:
	movi.n	a8, 59
	bltu	a8, a7, .LBB152_16
	l32r	a8, .LCPI152_8
	add.n	a8, a5, a8
	l16ui	a8, a8, 0
	movi.n	a6, 1
.LBB152_14:
	l32r	a9, .LCPI152_9
	and	a9, a8, a9
	srli	a10, a7, 2
	ssr	a10
	srl	a9, a9
	and	a9, a9, a6
	bnez	a9, .LBB152_24
	addi.n	a7, a7, 1
	bne	a7, a2, .LBB152_14
	j	.LBB152_17
.LBB152_16:
	bne	a7, a2, .LBB152_27
.LBB152_17:
	movi.n	a8, 2
	s8i	a8, a3, 94
	movi.n	a8, 1
	s8i	a8, a3, 89
	s32i	a2, a3, 84
	movi.n	a9, 0
	s32i.n	a9, a3, 0
	l8ui	a10, a3, 92
	movi	a2, 255
	bnez	a10, .LBB152_5
	l8ui	a10, a15, 0
	beqz	a10, .LBB152_44
	l8ui	a10, a3, 91
	beqi	a10, 1, .LBB152_20
	j	.LBB152_45
.LBB152_20:
	l32r	a9, .LCPI152_33
	add.n	a9, a5, a9
	l8ui	a9, a9, 0
	bnez	a9, .LBB152_5
	j	.LBB152_46
.LBB152_21:
	s8i	a8, a3, 88
	retw.n
.LBB152_22:
	l32i	a11, a1, 336
	l32r	a8, .LCPI152_41
	mov.n	a10, a6
	callx8	a8
	l32i	a5, a1, 92
	beqz	a10, .LBB152_38
	movi.n	a2, 6
	retw.n
.LBB152_24:
	bnez	a7, .LBB152_28
	movi.n	a7, 0
	mov.n	a9, a7
	movi.n	a2, 0
	l32i	a8, a1, 92
	s32i.n	a15, a1, 60
	bne	a8, a2, .LBB152_31
.LBB152_26:
	movi.n	a10, 1
	j	.LBB152_32
.LBB152_27:
	l32r	a8, .LCPI152_8
	add.n	a8, a5, a8
	l16ui	a8, a8, 0
.LBB152_28:
	mov.n	a6, a12
	mov.n	a2, a11
	movi.n	a9, 0
	movi.n	a10, 15
	movi.n	a11, 1
	mov.n	a12, a9
.LBB152_29:
	l32r	a13, .LCPI152_9
	and	a13, a8, a13
	srli	a14, a12, 2
	and	a14, a14, a10
	ssr	a14
	srl	a13, a13
	and	a13, a13, a11
	add.n	a9, a9, a13
	addi.n	a12, a12, 1
	bne	a7, a12, .LBB152_29
	mov.n	a11, a2
	movi.n	a2, 0
	l32i	a8, a1, 92
	s32i.n	a15, a1, 60
	beq	a8, a2, .LBB152_26
.LBB152_31:
	movi.n	a10, 2
.LBB152_32:
	s32i.n	a10, a1, 44
	s32i.n	a11, a1, 56
	add.n	a8, a11, a8
	addx2	a8, a9, a8
	s32i.n	a8, a1, 52
	movi.n	a8, 3
	and	a10, a7, a8
	l32r	a8, .LCPI152_10
	callx8	a8
	mov.n	a12, a10
	mov.n	a13, a11
	l32r	a8, .LCPI152_11
	add.n	a8, a5, a8
	l8ui	a9, a8, 0
	l32r	a11, .LCPI152_12
	l32r	a10, .LCPI152_13
	movi.n	a8, 1
	s32i.n	a9, a1, 36
	ssl	a9
	s32i.n	a8, a1, 48
	sll	a8, a8
	movi.n	a9, 46
	and	a8, a8, a9
	beqz	a8, .LBB152_34
	movi.n	a10, 0
	mov.n	a11, a10
.LBB152_34:
	l32r	a8, .LCPI152_14
	callx8	a8
	mov.n	a14, a10
	mov.n	a15, a11
	l32i.n	a8, a1, 48
	and	a8, a6, a8
	beqz	a8, .LBB152_79
	s32i.n	a2, a1, 40
	movi	a8, 344
	mull	a8, a7, a8
	add.n	a8, a5, a8
	movi	a9, 888
	add.n	a4, a8, a9
	l32i	a8, a1, 92
	bnez	a8, .LBB152_63
	s32i.n	a4, a1, 28
	l32r	a13, .LCPI152_12
	l32r	a12, .LCPI152_13
	l32r	a8, .LCPI152_17
	l32i.n	a9, a1, 36
	addx4	a8, a9, a8
	l32i.n	a8, a8, 0
	jx	a8
.LBB152_37:
	movi.n	a12, 0
	mov.n	a13, a12
	j	.LBB152_49
.LBB152_38:
	movi.n	a6, 0
	s32i.n	a6, a3, 0
	addi	a11, a1, 100
	movi.n	a12, 76
	l32r	a8, .LCPI152_42
	l32i	a10, a1, 72
	callx8	a8
	l32i	a8, a1, 76
	s8i	a8, a3, 89
	l32i	a8, a1, 80
	s8i	a8, a3, 88
	l32i.n	a8, a1, 56
	s32i	a8, a3, 80
	addi.n	a8, a5, 1
	and	a9, a8, a2
	movi.n	a10, 2
	beq	a9, a10, .LBB152_40
	mov.n	a11, a6
	j	.LBB152_41
.LBB152_40:
	movi.n	a11, 1
.LBB152_41:
	l32i.n	a4, a1, 60
	l32i	a12, a1, 84
	add.n	a11, a7, a11
	s32i	a11, a3, 84
	l16ui	a11, a1, 96
	s16i	a11, a4, 0
	l8ui	a11, a1, 98
	s8i	a11, a4, 2
	l32i	a11, a1, 88
	s8i	a11, a3, 94
	s8i	a12, a3, 95
	beq	a9, a10, .LBB152_43
	mov.n	a6, a8
.LBB152_43:
	s8i	a6, a3, 93
	retw.n
.LBB152_44:
	s8i	a8, a15, 0
	l32r	a10, .LCPI152_32
	add.n	a10, a5, a10
	l8ui	a11, a10, 0
	addi.n	a11, a11, 1
	s8i	a11, a10, 0
	l8ui	a10, a3, 91
	bnei	a10, 1, .LBB152_45
	j	.LBB152_20
.LBB152_45:
	s8i	a9, a3, 88
	l32r	a9, .LCPI152_33
	add.n	a9, a5, a9
	l8ui	a9, a9, 0
	bnez	a9, .LBB152_5
.LBB152_46:
	l32r	a9, .LCPI152_34
	add.n	a9, a5, a9
	s8i	a8, a9, 0
	l32r	a9, .LCPI152_33
	add.n	a9, a5, a9
	s16i	a8, a9, 0
	retw.n
.LBB152_47:
	l32r	a13, .LCPI152_18
	l32r	a12, .LCPI152_19
	j	.LBB152_49
.LBB152_48:
	l32r	a13, .LCPI152_20
	l32r	a12, .LCPI152_13
.LBB152_49:
	movi.n	a4, 0
	s32i.n	a4, a5, 4
	l32i.n	a6, a5, 0
	movi.n	a2, 1
	s32i.n	a2, a5, 0
	l32r	a8, .LCPI152_21
	s32i.n	a14, a1, 24
	mov.n	a10, a14
	s32i.n	a15, a1, 20
	mov.n	a11, a15
	callx8	a8
	and	a8, a6, a2
	bne	a8, a4, .LBB152_52
	mov.n	a6, a4
	beq	a8, a4, .LBB152_53
.LBB152_51:
	l32i.n	a13, a5, 12
	j	.LBB152_54
.LBB152_52:
	l32i.n	a6, a5, 8
	bne	a8, a4, .LBB152_51
.LBB152_53:
	mov.n	a13, a4
.LBB152_54:
	l32r	a8, .LCPI152_22
	s32i.n	a10, a1, 32
	s32i.n	a11, a1, 16
	mov.n	a12, a6
	s32i.n	a13, a1, 36
	callx8	a8
	movi.n	a2, -1
	mov.n	a8, a6
	s32i.n	a10, a1, 12
	bge	a2, a10, .LBB152_56
	l32i.n	a8, a1, 32
.LBB152_56:
	s32i.n	a8, a1, 8
	l32r	a8, .LCPI152_23
	mov.n	a10, a6
	l32i.n	a11, a1, 36
	mov.n	a12, a6
	mov.n	a13, a11
	callx8	a8
	l32i.n	a8, a1, 32
	bne	a10, a4, .LBB152_58
	l32i.n	a8, a1, 8
.LBB152_58:
	s32i.n	a8, a5, 8
	l32i.n	a14, a1, 24
	l32i.n	a15, a1, 20
	l32i.n	a8, a1, 16
	l32i.n	a9, a1, 12
	bge	a2, a9, .LBB152_60
	s32i.n	a8, a1, 36
.LBB152_60:
	bne	a10, a4, .LBB152_62
	l32i.n	a8, a1, 36
.LBB152_62:
	s32i.n	a8, a5, 12
	l32i.n	a4, a1, 28
.LBB152_63:
	l32i	a8, a1, 64
	addi.n	a13, a8, 1
	l32r	a8, .LCPI152_24
	mov.n	a10, a4
	l32i.n	a11, a1, 52
	l32i.n	a12, a1, 44
	mov.n	a5, a14
	mov.n	a6, a15
	callx8	a8
	l32i	a2, a1, 68
	bnez	a10, .LBB152_5
	l32r	a8, .LCPI152_25
	mov.n	a10, a5
	mov.n	a11, a6
	l32i.n	a2, a1, 40
	mov.n	a12, a2
	mov.n	a13, a2
	callx8	a8
	bge	a2, a10, .LBB152_70
	l32r	a8, .LCPI152_30
	mov.n	a10, a4
	l32i.n	a11, a1, 52
	callx8	a8
	bnez	a10, .LBB152_71
	l32i	a8, a1, 92
	addi.n	a9, a8, 1
	movi	a8, 255
	and	a8, a9, a8
	movi.n	a10, 2
	mov.n	a11, a2
	beq	a8, a10, .LBB152_68
	mov.n	a11, a9
.LBB152_68:
	l32i	a4, a1, 84
	l32i	a5, a1, 80
	l32i	a6, a1, 76
	s32i	a11, a1, 92
	beq	a8, a10, .LBB152_73
	mov.n	a8, a2
	j	.LBB152_74
.LBB152_70:
	movi	a8, 336
	add.n	a8, a1, a8
	addi	a10, a8, 0
	l32r	a8, .LCPI152_26
	mov.n	a11, a4
	l32i.n	a12, a1, 52
	callx8	a8
	l32i	a8, a1, 336
	beqz	a8, .LBB152_72
.LBB152_71:
	movi.n	a2, 6
	retw.n
.LBB152_72:
	movi	a8, 256
	add.n	a8, a1, a8
	addi	a8, a8, 0
	addi.n	a6, a8, 2
	movi	a8, 336
	add.n	a8, a1, a8
	addi	a8, a8, 0
	addi.n	a11, a8, 4
	movi.n	a5, 76
	l32r	a8, .LCPI152_27
	mov.n	a10, a6
	mov.n	a12, a5
	callx8	a8
	movi	a8, 178
	add.n	a8, a1, a8
	addi	a8, a8, 0
	addi.n	a2, a8, 2
	l32r	a8, .LCPI152_28
	mov.n	a10, a2
	mov.n	a11, a6
	mov.n	a12, a5
	callx8	a8
	addi	a10, a1, 100
	l32r	a8, .LCPI152_29
	mov.n	a11, a2
	mov.n	a12, a5
	callx8	a8
	l32i.n	a2, a1, 48
	l32i	a4, a1, 84
	l32i	a5, a1, 80
	l32i	a6, a1, 76
	l32i	a10, a1, 72
	j	.LBB152_75
.LBB152_73:
	movi.n	a8, 1
.LBB152_74:
	l32i	a10, a1, 72
	add.n	a7, a7, a8
.LBB152_75:
	s32i.n	a2, a3, 0
	addi	a11, a1, 100
	movi.n	a12, 76
	l32r	a8, .LCPI152_31
	callx8	a8
	s8i	a6, a3, 89
	s8i	a5, a3, 88
	s32i	a7, a3, 84
	l32i.n	a8, a1, 56
	s32i	a8, a3, 80
	l16ui	a8, a1, 96
	l32i.n	a9, a1, 60
	s16i	a8, a9, 0
	l8ui	a8, a1, 98
	s8i	a8, a9, 2
	l32i	a8, a1, 92
	s8i	a8, a3, 93
	l32i	a8, a1, 88
	s8i	a8, a3, 94
	s8i	a4, a3, 95
	movi	a2, 255
	retw.n
.LBB152_76:
	movi.n	a11, 8
	l32r	a12, .LCPI152_1
	l32r	a8, .LCPI152_2
	callx8	a8
.LBB152_77:
	movi.n	a11, 8
	l32r	a12, .LCPI152_4
	l32r	a8, .LCPI152_5
	mov.n	a10, a13
	callx8	a8
.LBB152_78:
	movi.n	a11, 60
	l32r	a12, .LCPI152_36
	l32r	a8, .LCPI152_37
	mov.n	a10, a7
	callx8	a8
.LBB152_79:
	movi.n	a11, 60
	l32r	a12, .LCPI152_15
	l32r	a8, .LCPI152_16
	mov.n	a10, a7
	callx8	a8
.Lfunc_end152:
	.size	_RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor12end_job_step, .Lfunc_end152-_RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor12end_job_step
	.section	.rodata._RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor12end_job_step,"a",@progbits
	.p2align	2, 0x0
.LJTI152_0:
	.word	.LBB152_49
	.word	.LBB152_37
	.word	.LBB152_48
	.word	.LBB152_37
	.word	.LBB152_47
	.word	.LBB152_37
	.word	.LBB152_47

	.literal_position
	.literal .LCPI153_0, 21560
	.literal .LCPI153_1, 21562
	.literal .LCPI153_2, 1431655765
	.literal .LCPI153_3, 858993459
	.literal .LCPI153_4, 252645135
	.literal .LCPI153_5, 16843009
	.literal .LCPI153_6, 21552
	.literal .LCPI153_7, memset
	.literal .LCPI153_8, 16777217
	.literal .LCPI153_9, 21564
	.literal .LCPI153_10, 21557
	.literal .LCPI153_11, 21556
	.literal .LCPI153_12, 21548
	.literal .LCPI153_13, .Lanon.666d57d7a9e5414bb3373626d290350f.205
	.literal .LCPI153_14, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI153_15, 21536
	.literal .LCPI153_16, 21544
	.literal .LCPI153_17, .Lanon.666d57d7a9e5414bb3373626d290350f.206
	.literal .LCPI153_18, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI153_19, 21528
	.section	.rodata._RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor12end_job_step,"a",@progbits
	.section	.text._RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor13queue_removal,"ax",@progbits
	.p2align	2
	.type	_RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor13queue_removal,@function
_RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor13queue_removal:
	entry	a1, 48
	l32r	a8, .LCPI153_0
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqz	a8, .LBB153_3
	movi	a12, 255
	beqz	a3, .LBB153_11
	l32r	a8, .LCPI153_9
	add.n	a8, a2, a8
	movi.n	a9, 0
	s8i	a9, a8, 0
	mov.n	a2, a12
	retw.n
.LBB153_3:
	l8ui	a9, a2, 104
	movi.n	a8, 0
	mov.n	a12, a8
	bnei	a9, 1, .LBB153_18
	l8ui	a9, a2, 200
	bnei	a9, 1, .LBB153_12
	movi	a9, 296
	add.n	a9, a2, a9
	l8ui	a9, a9, 0
	bnei	a9, 1, .LBB153_13
	movi	a9, 392
	add.n	a9, a2, a9
	l8ui	a9, a9, 0
	bnei	a9, 1, .LBB153_14
	movi	a9, 488
	add.n	a9, a2, a9
	l8ui	a9, a9, 0
	bnei	a9, 1, .LBB153_15
	movi	a9, 584
	add.n	a9, a2, a9
	l8ui	a9, a9, 0
	bnei	a9, 1, .LBB153_16
	movi	a9, 680
	add.n	a9, a2, a9
	l8ui	a9, a9, 0
	bnei	a9, 1, .LBB153_17
	movi	a9, 776
	add.n	a9, a2, a9
	l8ui	a9, a9, 0
	movi.n	a12, 7
	beqz	a9, .LBB153_18
.LBB153_11:
	mov.n	a2, a12
	retw.n
.LBB153_12:
	movi.n	a12, 1
	j	.LBB153_18
.LBB153_13:
	movi.n	a12, 2
	j	.LBB153_18
.LBB153_14:
	movi.n	a12, 3
	j	.LBB153_18
.LBB153_15:
	movi.n	a12, 4
	j	.LBB153_18
.LBB153_16:
	movi.n	a12, 5
	j	.LBB153_18
.LBB153_17:
	movi.n	a12, 6
.LBB153_18:
	l32r	a9, .LCPI153_1
	add.n	a9, a2, a9
	l16ui	a9, a9, 0
	srli	a10, a9, 1
	l32r	a11, .LCPI153_2
	and	a10, a10, a11
	sub	a9, a9, a10
	l32r	a10, .LCPI153_3
	and	a11, a9, a10
	srli	a9, a9, 2
	and	a9, a9, a10
	add.n	a9, a11, a9
	srli	a10, a9, 4
	add.n	a9, a9, a10
	l32r	a10, .LCPI153_4
	and	a9, a9, a10
	l32r	a10, .LCPI153_5
	mull	a9, a9, a10
	extui	a9, a9, 21, 11
	movi	a10, 2040
	and	a4, a9, a10
	l32r	a9, .LCPI153_6
	add.n	a9, a2, a9
	l32i.n	a7, a9, 0
	add.n	a9, a7, a4
	bgeu	a9, a7, .LBB153_20
	movi.n	a8, 1
.LBB153_20:
	bnez	a8, .LBB153_29
	addi	a8, a2, 16
	s32i.n	a9, a1, 0
	movi	a9, 96
	s32i.n	a12, a1, 4
	mull	a9, a12, a9
	add.n	a5, a8, a9
	movi.n	a6, 0
	movi.n	a12, 80
	l32r	a8, .LCPI153_7
	mov.n	a10, a5
	mov.n	a11, a6
	callx8	a8
	s8i	a6, a5, 94
	s8i	a6, a5, 93
	s8i	a4, a5, 92
	l32r	a8, .LCPI153_8
	s32i	a8, a5, 88
	s32i	a6, a5, 84
	s32i	a7, a5, 80
	l32r	a8, .LCPI153_6
	add.n	a8, a2, a8
	l32i.n	a9, a1, 0
	s32i.n	a9, a8, 0
	beqz	a3, .LBB153_23
	l32r	a8, .LCPI153_9
	add.n	a8, a2, a8
	s8i	a6, a8, 0
.LBB153_23:
	l32r	a8, .LCPI153_10
	add.n	a8, a2, a8
	movi.n	a9, 1
	s8i	a9, a8, 0
	l32r	a8, .LCPI153_11
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqz	a8, .LBB153_26
	l32r	a8, .LCPI153_16
	add.n	a8, a2, a8
	l32i.n	a10, a8, 0
	l32i.n	a11, a1, 4
	bgeui	a10, 8, .LBB153_30
	add.n	a8, a2, a10
	l32r	a9, .LCPI153_19
	add.n	a8, a8, a9
	s8i	a11, a8, 0
	l32r	a8, .LCPI153_16
	j	.LBB153_28
.LBB153_26:
	l32r	a8, .LCPI153_12
	add.n	a8, a2, a8
	l32i.n	a10, a8, 0
	l32i.n	a11, a1, 4
	bgeui	a10, 8, .LBB153_31
	add.n	a8, a2, a10
	l32r	a9, .LCPI153_15
	add.n	a8, a8, a9
	s8i	a11, a8, 0
	l32r	a8, .LCPI153_12
.LBB153_28:
	add.n	a8, a2, a8
	l32i.n	a9, a8, 0
	addi.n	a9, a9, 1
	s32i.n	a9, a8, 0
	movi	a12, 255
	mov.n	a2, a12
	retw.n
.LBB153_29:
	movi.n	a12, 7
	mov.n	a2, a12
	retw.n
.LBB153_30:
	movi.n	a11, 8
	l32r	a12, .LCPI153_17
	l32r	a8, .LCPI153_18
	callx8	a8
.LBB153_31:
	movi.n	a11, 8
	l32r	a12, .LCPI153_13
	l32r	a8, .LCPI153_14
	callx8	a8
.Lfunc_end153:
	.size	_RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor13queue_removal, .Lfunc_end153-_RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor13queue_removal

	.literal_position
	.literal .LCPI154_0, _RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor13queue_removal
	.section	.text._RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor13queue_removal,"ax",@progbits
	.section	.text._RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor17remove_when_shown,"ax",@progbits
	.global	_RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor17remove_when_shown
	.p2align	2
	.type	_RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor17remove_when_shown,@function
_RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor17remove_when_shown:
	entry	a1, 32
	mov.n	a10, a2
	movi.n	a11, 0
	l32r	a8, .LCPI154_0
	callx8	a8
	mov.n	a2, a10
	retw.n
.Lfunc_end154:
	.size	_RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor17remove_when_shown, .Lfunc_end154-_RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor17remove_when_shown

	.literal_position
	.literal .LCPI155_0, 21566
	.literal .LCPI155_1, 21544
	.literal .LCPI155_2, _RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor12end_job_step
	.section	.text._RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor17remove_when_shown,"ax",@progbits
	.section	.text._RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor18next_command_event,"ax",@progbits
	.global	_RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor18next_command_event
	.p2align	2
	.type	_RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor18next_command_event,@function
_RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor18next_command_event:
	entry	a1, 48
	mov.n	a7, a2
	movi.n	a6, 1
	movi.n	a4, 0
	movi.n	a8, 2
	s32i.n	a8, a1, 0
	l32r	a3, .LCPI155_2
	movi	a5, 255
.LBB155_1:
	l32r	a8, .LCPI155_0
	add.n	a8, a7, a8
	l8ui	a8, a8, 0
	bnez	a8, .LBB155_7
	l32r	a8, .LCPI155_1
	add.n	a8, a7, a8
	l32i.n	a8, a8, 0
	mov.n	a2, a6
	bne	a8, a4, .LBB155_4
	mov.n	a2, a4
.LBB155_4:
	beqz	a8, .LBB155_8
	mov.n	a10, a7
	callx8	a3
	and	a8, a10, a5
	beq	a8, a5, .LBB155_1
	mov.n	a3, a10
	retw.n
.LBB155_7:
	l32r	a8, .LCPI155_0
	add.n	a8, a7, a8
	movi.n	a2, 0
	s8i	a2, a8, 0
	movi.n	a10, 1
	mov.n	a3, a10
	retw.n
.LBB155_8:
	l32i.n	a10, a1, 0
	mov.n	a3, a10
	retw.n
.Lfunc_end155:
	.size	_RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor18next_command_event, .Lfunc_end155-_RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor18next_command_event

	.literal_position
	.literal .LCPI156_0, _RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor10initialize
	.literal .LCPI156_1, 21648
	.literal .LCPI156_2, memcpy
	.section	.text._RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor18next_command_event,"ax",@progbits
	.section	.text._RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor3new,"ax",@progbits
	.global	_RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor3new
	.p2align	2
	.type	_RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor3new,@function
_RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor3new:
	entry	a1, 21696
	mov.n	a15, a6
	mov.n	a14, a5
	mov.n	a13, a4
	mov.n	a12, a3
	movi	a8, 152
	addmi	a8, a8, 21504
	add.n	a8, a1, a8
	addi	a10, a8, 0
	addi	a11, a1, 8
	l32r	a8, .LCPI156_0
	callx8	a8
	movi	a8, 152
	addmi	a8, a8, 21504
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	bnei	a8, 1, .LBB156_2
	movi	a8, 153
	addmi	a8, a8, 21504
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	movi.n	a9, -1
	s32i.n	a9, a2, 4
	s32i.n	a9, a2, 0
	s8i	a8, a2, 8
	retw.n
.LBB156_2:
	addi	a11, a1, 8
	l32r	a12, .LCPI156_1
	l32r	a8, .LCPI156_2
	mov.n	a10, a2
	callx8	a8
	retw.n
.Lfunc_end156:
	.size	_RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor3new, .Lfunc_end156-_RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor3new

	.literal_position
	.literal .LCPI157_0, .Lanon.666d57d7a9e5414bb3373626d290350f.207
	.literal .LCPI157_1, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI157_2, 21645
	.literal .LCPI157_3, 21560
	.literal .LCPI157_4, 21566
	.literal .LCPI157_5, 21644
	.literal .LCPI157_6, 21567
	.literal .LCPI157_7, 21568
	.literal .LCPI157_8, 21559
	.literal .LCPI157_9, 21564
	.literal .LCPI157_10, 21565
	.section	.text._RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor3new,"ax",@progbits
	.section	.text._RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor8resolved,"ax",@progbits
	.p2align	2
	.type	_RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor8resolved,@function
_RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor8resolved:
	entry	a1, 32
	movi	a9, 255
	and	a8, a3, a9
	beqz	a8, .LBB157_11
	addi.n	a10, a3, -1
	and	a10, a10, a9
	movi.n	a11, 9
	bltu	a8, a11, .LBB157_2
	j	.LBB157_21
.LBB157_2:
	movi	a8, 96
	mull	a8, a10, a8
	add.n	a10, a2, a8
	l8ui	a11, a10, 104
	movi.n	a8, 6
	beqz	a11, .LBB157_13
	addi	a10, a10, 16
	l8ui	a11, a10, 92
	beqz	a11, .LBB157_13
	addi.n	a8, a11, -1
	s8i	a8, a10, 92
	and	a8, a8, a9
	bnez	a8, .LBB157_10
	l8ui	a11, a10, 89
	movi.n	a8, 1
	and	a11, a11, a8
	beqz	a11, .LBB157_10
	l8ui	a11, a10, 90
	beqz	a11, .LBB157_19
	l8ui	a11, a10, 91
	beqi	a11, 1, .LBB157_8
	j	.LBB157_20
.LBB157_8:
	l32r	a10, .LCPI157_3
	add.n	a10, a2, a10
	l8ui	a10, a10, 0
	bnez	a10, .LBB157_10
.LBB157_9:
	l32r	a10, .LCPI157_4
	add.n	a10, a2, a10
	s8i	a8, a10, 0
	l32r	a10, .LCPI157_3
	add.n	a10, a2, a10
	s16i	a8, a10, 0
.LBB157_10:
	mov.n	a8, a9
	mov.n	a2, a8
	retw.n
.LBB157_11:
	l32r	a8, .LCPI157_5
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqz	a8, .LBB157_14
	l32r	a9, .LCPI157_5
	add.n	a9, a2, a9
	addi.n	a10, a8, -1
	s8i	a10, a9, 0
	movi	a8, 255
	and	a9, a10, a8
	beqz	a9, .LBB157_15
.LBB157_13:
	mov.n	a2, a8
	retw.n
.LBB157_14:
	movi.n	a8, 6
	mov.n	a2, a8
	retw.n
.LBB157_15:
	l32r	a9, .LCPI157_6
	add.n	a10, a2, a9
	movi.n	a9, 1
	s8i	a9, a10, 0
	l32r	a10, .LCPI157_7
	add.n	a10, a2, a10
	l8ui	a10, a10, 0
	bltui	a10, 4, .LBB157_13
	l32r	a10, .LCPI157_9
	add.n	a10, a2, a10
	l8ui	a10, a10, 0
	bnei	a10, 1, .LBB157_13
	l32r	a10, .LCPI157_8
	add.n	a10, a2, a10
	l8ui	a10, a10, 0
	and	a10, a10, a9
	bnez	a10, .LBB157_13
	l32r	a10, .LCPI157_10
	add.n	a10, a2, a10
	s8i	a9, a10, 0
	l32r	a10, .LCPI157_8
	add.n	a10, a2, a10
	s8i	a9, a10, 0
	mov.n	a2, a8
	retw.n
.LBB157_19:
	s8i	a8, a10, 90
	l32r	a11, .LCPI157_2
	add.n	a11, a2, a11
	l8ui	a12, a11, 0
	addi.n	a12, a12, 1
	s8i	a12, a11, 0
	l8ui	a11, a10, 91
	bnei	a11, 1, .LBB157_20
	j	.LBB157_8
.LBB157_20:
	movi.n	a11, 0
	s8i	a11, a10, 88
	l32r	a10, .LCPI157_3
	add.n	a10, a2, a10
	l8ui	a10, a10, 0
	beqz	a10, .LBB157_9
	j	.LBB157_10
.LBB157_21:
	movi.n	a11, 8
	l32r	a12, .LCPI157_0
	l32r	a8, .LCPI157_1
	callx8	a8
.Lfunc_end157:
	.size	_RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor8resolved, .Lfunc_end157-_RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor8resolved

	.literal_position
	.literal .LCPI158_0, 2147483647
	.literal .LCPI158_1, 2146435072
	.literal .LCPI158_2, __gedf2
	.literal .LCPI158_3, 1071644672
	.literal .LCPI158_4, __ltdf2
	.section	.text._RNvMs_NtCsjJ35ykBksse_12wanted_round17line_presentationNtB4_5Actor8resolved,"ax",@progbits
	.section	.text._RNvMs_NtCsjJ35ykBksse_12wanted_round19sticky_presentationNtB4_11SourceTimer7restore,"ax",@progbits
	.global	_RNvMs_NtCsjJ35ykBksse_12wanted_round19sticky_presentationNtB4_11SourceTimer7restore
	.p2align	2
	.type	_RNvMs_NtCsjJ35ykBksse_12wanted_round19sticky_presentationNtB4_11SourceTimer7restore,@function
_RNvMs_NtCsjJ35ykBksse_12wanted_round19sticky_presentationNtB4_11SourceTimer7restore:
	entry	a1, 32
	l32r	a8, .LCPI158_0
	and	a8, a5, a8
	l32r	a9, .LCPI158_1
	blt	a8, a9, .LBB158_2
.LBB158_1:
	movi.n	a8, 2
	s8i	a8, a2, 1
	movi.n	a7, 1
	s8i	a7, a2, 0
	retw.n
.LBB158_2:
	movi.n	a12, 0
	l32r	a8, .LCPI158_2
	mov.n	a10, a4
	mov.n	a11, a5
	mov.n	a13, a12
	callx8	a8
	bltz	a10, .LBB158_1
	movi.n	a7, 0
	l32r	a13, .LCPI158_3
	l32r	a8, .LCPI158_4
	mov.n	a10, a4
	mov.n	a11, a5
	mov.n	a12, a7
	callx8	a8
	movi.n	a8, -1
	blt	a8, a10, .LBB158_1
	s32i.n	a4, a2, 8
	s32i.n	a5, a2, 12
	s8i	a7, a2, 0
	retw.n
.Lfunc_end158:
	.size	_RNvMs_NtCsjJ35ykBksse_12wanted_round19sticky_presentationNtB4_11SourceTimer7restore, .Lfunc_end158-_RNvMs_NtCsjJ35ykBksse_12wanted_round19sticky_presentationNtB4_11SourceTimer7restore
