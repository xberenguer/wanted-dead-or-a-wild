	.file	"wanted_tile_animation_check.953d79cbbff8b4a4-cgu.0"
	.section	.text._RINvMNtCsjJ35ykBksse_12wanted_round14tile_animationNtB3_8Animator12reset_fieldsNtCscOoUn4wAgGm_27wanted_tile_animation_check7SurfaceEB1h_,"ax",@progbits
	.p2align	2
	.type	_RINvMNtCsjJ35ykBksse_12wanted_round14tile_animationNtB3_8Animator12reset_fieldsNtCscOoUn4wAgGm_27wanted_tile_animation_check7SurfaceEB1h_,@function
_RINvMNtCsjJ35ykBksse_12wanted_round14tile_animationNtB3_8Animator12reset_fieldsNtCscOoUn4wAgGm_27wanted_tile_animation_check7SurfaceEB1h_:
	entry	a1, 32
	l32i.n	a8, a2, 32
	bnei	a8, 1, .LBB0_4
	l32i.n	a8, a2, 36
	bgeu	a8, a4, .LBB0_5
	movi.n	a9, 56
	mull	a8, a8, a9
	add.n	a8, a3, a8
	l8ui	a8, a8, 53
	beqz	a8, .LBB0_4
	movi.n	a2, 2
	retw.n
.LBB0_4:
	l32i.n	a8, a2, 56
	l32i.n	a9, a2, 60
	s32i.n	a9, a5, 36
	s32i.n	a8, a5, 32
	l32i.n	a8, a2, 12
	l32i.n	a9, a2, 4
	s32i.n	a9, a5, 4
	s32i.n	a8, a5, 12
	l32i.n	a8, a2, 0
	l32i.n	a9, a2, 8
	s32i.n	a9, a5, 8
	s32i.n	a8, a5, 0
	l32i.n	a8, a2, 28
	l32i.n	a9, a2, 20
	s32i.n	a9, a5, 20
	s32i.n	a8, a5, 28
	l32i.n	a8, a2, 16
	l32i.n	a9, a2, 24
	s32i.n	a9, a5, 24
	s32i.n	a8, a5, 16
	movi.n	a8, 0
	s32i	a8, a2, 100
	movi.n	a9, -1
	s32i	a9, a2, 108
	s32i	a8, a2, 96
	s32i.n	a8, a2, 32
	s32i.n	a8, a2, 40
	movi	a2, 255
	retw.n
.LBB0_5:
	movi.n	a2, 1
	retw.n
.Lfunc_end0:
	.size	_RINvMNtCsjJ35ykBksse_12wanted_round14tile_animationNtB3_8Animator12reset_fieldsNtCscOoUn4wAgGm_27wanted_tile_animation_check7SurfaceEB1h_, .Lfunc_end0-_RINvMNtCsjJ35ykBksse_12wanted_round14tile_animationNtB3_8Animator12reset_fieldsNtCscOoUn4wAgGm_27wanted_tile_animation_check7SurfaceEB1h_

	.literal_position
	.literal .LCPI1_0, 2147483647
	.literal .LCPI1_1, 1048575
	.literal .LCPI1_2, 2146435072
	.literal .LCPI1_3, -1048576
	.literal .LCPI1_4, 2145386496
	.literal .LCPI1_5, .LJTI1_0
	.literal .LCPI1_6, 1072693248
	.literal .LCPI1_7, __divdf3
	.literal .LCPI1_8, __floatsidf
	.literal .LCPI1_9, __muldf3
	.section	.text._RINvMNtCsjJ35ykBksse_12wanted_round14tile_animationNtB3_8Animator12reset_fieldsNtCscOoUn4wAgGm_27wanted_tile_animation_check7SurfaceEB1h_,"ax",@progbits
	.section	.text._RINvMNtCsjJ35ykBksse_12wanted_round14tile_animationNtB3_8Animator4playNtCscOoUn4wAgGm_27wanted_tile_animation_check7SurfaceEB18_,"ax",@progbits
	.p2align	2
	.type	_RINvMNtCsjJ35ykBksse_12wanted_round14tile_animationNtB3_8Animator4playNtCscOoUn4wAgGm_27wanted_tile_animation_check7SurfaceEB18_,@function
_RINvMNtCsjJ35ykBksse_12wanted_round14tile_animationNtB3_8Animator4playNtCscOoUn4wAgGm_27wanted_tile_animation_check7SurfaceEB18_:
	entry	a1, 112
	movi.n	a8, 1
	bltu	a5, a4, .LBB1_1
	j	.LBB1_143
.LBB1_1:
	movi.n	a14, 56
	mull	a9, a5, a14
	add.n	a10, a3, a9
	l8ui	a9, a10, 53
	movi.n	a13, 2
	beqz	a9, .LBB1_3
.LBB1_2:
	mov.n	a8, a13
	mov.n	a2, a8
	retw.n
.LBB1_3:
	l32i.n	a12, a10, 0
	l32i.n	a11, a10, 20
	addi.n	a15, a11, -1
	mov.n	a9, a15
	bnei	a12, 1, .LBB1_5
	l32i.n	a9, a10, 4
.LBB1_5:
	bgei	a11, 1, .LBB1_6
	j	.LBB1_143
.LBB1_6:
	s32i.n	a13, a1, 48
	s32i.n	a12, a1, 56
	l32i.n	a12, a10, 16
	min	a9, a15, a9
	s32i	a9, a1, 64
	s32i.n	a11, a1, 60
	_slli	a9, a11, 3
	s32i.n	a12, a1, 52
	mov.n	a11, a12
.LBB1_7:
	beqz	a9, .LBB1_143
	addi	a9, a9, -8
	addi.n	a12, a11, 8
	l32i.n	a13, a11, 0
	mov.n	a11, a12
	beqz	a13, .LBB1_7
	s32i.n	a15, a1, 24
	s32i.n	a7, a1, 28
	s32i.n	a6, a1, 20
	s32i.n	a2, a1, 36
	l32i.n	a7, a10, 40
	movi.n	a8, 1
	movi.n	a15, 0
	mov.n	a9, a8
	beq	a7, a15, .LBB1_11
	mov.n	a9, a15
.LBB1_11:
	l32i.n	a12, a10, 44
	l32r	a11, .LCPI1_0
	s32i.n	a12, a1, 44
	and	a12, a12, a11
	sub	a6, a12, a9
	l32r	a2, .LCPI1_1
	mov.n	a11, a8
	bgeu	a6, a2, .LBB1_12
	j	.LBB1_107
.LBB1_12:
	mov.n	a11, a15
	mov.n	a9, a8
	bne	a7, a15, .LBB1_13
	j	.LBB1_108
.LBB1_13:
	mov.n	a13, a9
	bne	a6, a2, .LBB1_14
	j	.LBB1_109
.LBB1_14:
	mov.n	a13, a11
	mov.n	a2, a8
	l32i.n	a11, a1, 44
	blt	a11, a15, .LBB1_15
	j	.LBB1_110
.LBB1_15:
	or	a11, a7, a12
	mov.n	a6, a8
	beq	a11, a15, .LBB1_17
.LBB1_16:
	mov.n	a6, a15
.LBB1_17:
	s32i.n	a2, a1, 40
	and	a2, a13, a2
	l32r	a13, .LCPI1_2
	xor	a11, a12, a13
	s32i.n	a7, a1, 32
	or	a7, a7, a11
	mov.n	a11, a8
	bne	a7, a15, .LBB1_18
	j	.LBB1_111
.LBB1_18:
	mov.n	a11, a15
	or	a2, a6, a2
	mov.n	a6, a8
	blt	a13, a12, .LBB1_19
	j	.LBB1_112
.LBB1_19:
	or	a11, a2, a11
	beq	a12, a13, .LBB1_21
.LBB1_20:
	mov.n	a9, a6
.LBB1_21:
	or	a9, a11, a9
	l32r	a11, .LCPI1_3
	add.n	a12, a12, a11
	l32r	a13, .LCPI1_4
	mov.n	a11, a8
	l32i.n	a7, a1, 40
	bltu	a12, a13, .LBB1_23
	mov.n	a11, a15
.LBB1_23:
	and	a11, a11, a7
	or	a9, a9, a11
	bnez	a9, .LBB1_143
	l32i.n	a9, a10, 48
	movi.n	a12, 0
	max	a2, a9, a12
	l32i	a9, a1, 64
	bge	a9, a2, .LBB1_25
	j	.LBB1_143
.LBB1_25:
	l32i.n	a6, a10, 24
	mov.n	a9, a8
	beq	a6, a12, .LBB1_27
	mov.n	a9, a12
.LBB1_27:
	l32i.n	a7, a10, 28
	sub	a13, a7, a9
	l32r	a15, .LCPI1_1
	mov.n	a11, a8
	bgeu	a13, a15, .LBB1_28
	j	.LBB1_113
.LBB1_28:
	mov.n	a11, a12
	mov.n	a9, a8
	bne	a6, a12, .LBB1_29
	j	.LBB1_114
.LBB1_29:
	beq	a13, a15, .LBB1_31
.LBB1_30:
	mov.n	a9, a11
.LBB1_31:
	s32i.n	a2, a1, 16
	l32r	a11, .LCPI1_0
	and	a13, a7, a11
	or	a15, a6, a13
	mov.n	a11, a8
	beq	a15, a12, .LBB1_33
	mov.n	a11, a12
.LBB1_33:
	movi.n	a2, -1
	mov.n	a15, a8
	s32i.n	a7, a1, 12
	s32i	a2, a1, 64
	blt	a2, a7, .LBB1_35
	mov.n	a15, a12
.LBB1_35:
	or	a9, a11, a9
	l32r	a11, .LCPI1_3
	add.n	a13, a13, a11
	l32r	a7, .LCPI1_4
	mov.n	a11, a8
	bltu	a13, a7, .LBB1_37
	mov.n	a11, a12
.LBB1_37:
	and	a11, a11, a15
	or	a9, a9, a11
	beqi	a9, 1, .LBB1_38
	j	.LBB1_143
.LBB1_38:
	l32i.n	a7, a10, 32
	movi.n	a13, 1
	movi.n	a8, 0
	mov.n	a9, a13
	beq	a7, a8, .LBB1_40
	mov.n	a9, a8
.LBB1_40:
	l32i.n	a11, a10, 36
	s32i.n	a11, a1, 40
	sub	a12, a11, a9
	l32r	a15, .LCPI1_1
	mov.n	a11, a13
	bgeu	a12, a15, .LBB1_41
	j	.LBB1_115
.LBB1_41:
	mov.n	a11, a8
	mov.n	a9, a13
	bne	a7, a8, .LBB1_42
	j	.LBB1_116
.LBB1_42:
	beq	a12, a15, .LBB1_44
.LBB1_43:
	mov.n	a9, a11
.LBB1_44:
	l32r	a11, .LCPI1_0
	l32i.n	a12, a1, 40
	and	a12, a12, a11
	s32i.n	a7, a1, 8
	or	a15, a7, a12
	mov.n	a11, a13
	beq	a15, a8, .LBB1_46
	mov.n	a11, a8
.LBB1_46:
	mov.n	a15, a13
	l32i	a7, a1, 64
	l32i.n	a2, a1, 40
	blt	a7, a2, .LBB1_48
	mov.n	a15, a8
.LBB1_48:
	or	a9, a11, a9
	l32r	a11, .LCPI1_3
	add.n	a12, a12, a11
	l32r	a7, .LCPI1_4
	mov.n	a11, a13
	bltu	a12, a7, .LBB1_50
	mov.n	a11, a8
.LBB1_50:
	and	a8, a11, a15
	or	a8, a9, a8
	beqi	a8, 1, .LBB1_51
	j	.LBB1_2
.LBB1_51:
	l32i.n	a15, a10, 12
	l32i.n	a2, a10, 8
	l32i.n	a7, a10, 4
	l32i.n	a8, a1, 36
	l32i.n	a8, a8, 32
	l32i.n	a12, a1, 32
	l32i.n	a10, a1, 16
	beqi	a8, 1, .LBB1_52
	j	.LBB1_102
.LBB1_52:
	l32i.n	a8, a1, 36
	l32i.n	a8, a8, 36
	bltu	a8, a4, .LBB1_53
	j	.LBB1_2
.LBB1_53:
	mull	a8, a8, a14
	add.n	a10, a3, a8
	l8ui	a9, a10, 53
	l32i.n	a8, a1, 48
	bnez	a9, .LBB1_143
	l32i.n	a8, a10, 20
	addi.n	a11, a8, -1
	l32i.n	a9, a10, 0
	mov.n	a12, a11
	bnei	a9, 1, .LBB1_56
	l32i.n	a12, a10, 4
.LBB1_56:
	bgei	a8, 1, .LBB1_57
	j	.LBB1_2
.LBB1_57:
	l32i.n	a9, a10, 16
	min	a11, a11, a12
	_slli	a8, a8, 3
.LBB1_58:
	beqz	a8, .LBB1_2
	addi	a8, a8, -8
	addi.n	a12, a9, 8
	l32i.n	a14, a9, 0
	mov.n	a9, a12
	beqz	a14, .LBB1_58
	s32i.n	a7, a1, 0
	s32i.n	a15, a1, 4
	s32i.n	a6, a1, 48
	l32i.n	a14, a10, 40
	movi.n	a8, 1
	movi.n	a13, 0
	mov.n	a9, a8
	beq	a14, a13, .LBB1_62
	mov.n	a9, a13
.LBB1_62:
	l32i.n	a4, a10, 44
	l32r	a12, .LCPI1_0
	and	a12, a4, a12
	sub	a15, a12, a9
	l32r	a3, .LCPI1_1
	mov.n	a7, a8
	bgeu	a15, a3, .LBB1_63
	j	.LBB1_144
.LBB1_63:
	mov.n	a7, a13
	mov.n	a9, a8
	bne	a14, a13, .LBB1_64
	j	.LBB1_145
.LBB1_64:
	mov.n	a6, a9
	bne	a15, a3, .LBB1_65
	j	.LBB1_146
.LBB1_65:
	mov.n	a6, a7
	mov.n	a15, a8
	blt	a4, a13, .LBB1_66
	j	.LBB1_147
.LBB1_66:
	or	a7, a14, a12
	mov.n	a4, a8
	beq	a7, a13, .LBB1_68
.LBB1_67:
	mov.n	a4, a13
.LBB1_68:
	and	a7, a6, a15
	l32r	a6, .LCPI1_2
	xor	a3, a12, a6
	or	a3, a14, a3
	mov.n	a14, a8
	bne	a3, a13, .LBB1_69
	j	.LBB1_148
.LBB1_69:
	mov.n	a14, a13
	or	a4, a4, a7
	mov.n	a7, a8
	blt	a6, a12, .LBB1_70
	j	.LBB1_149
.LBB1_70:
	or	a14, a4, a14
	beq	a12, a6, .LBB1_72
.LBB1_71:
	mov.n	a9, a7
.LBB1_72:
	or	a9, a14, a9
	l32r	a14, .LCPI1_3
	add.n	a14, a12, a14
	l32r	a7, .LCPI1_4
	mov.n	a12, a8
	bltu	a14, a7, .LBB1_74
	mov.n	a12, a13
.LBB1_74:
	and	a12, a12, a15
	or	a9, a9, a12
	bnez	a9, .LBB1_143
	l32i.n	a9, a10, 48
	movi.n	a12, 0
	max	a9, a9, a12
	bge	a11, a9, .LBB1_76
	j	.LBB1_143
.LBB1_76:
	l32i.n	a9, a10, 24
	mov.n	a13, a8
	beq	a9, a12, .LBB1_78
	mov.n	a13, a12
.LBB1_78:
	l32i.n	a11, a10, 28
	sub	a14, a11, a13
	l32r	a15, .LCPI1_1
	mov.n	a7, a8
	bgeu	a14, a15, .LBB1_79
	j	.LBB1_150
.LBB1_79:
	mov.n	a7, a12
	mov.n	a13, a8
	bne	a9, a12, .LBB1_80
	j	.LBB1_151
.LBB1_80:
	beq	a14, a15, .LBB1_82
.LBB1_81:
	mov.n	a13, a7
.LBB1_82:
	l32r	a14, .LCPI1_0
	and	a14, a11, a14
	or	a9, a9, a14
	mov.n	a15, a8
	beq	a9, a12, .LBB1_84
	mov.n	a15, a12
.LBB1_84:
	mov.n	a9, a8
	l32i	a7, a1, 64
	blt	a7, a11, .LBB1_86
	mov.n	a9, a12
.LBB1_86:
	or	a11, a15, a13
	l32r	a13, .LCPI1_3
	add.n	a14, a14, a13
	l32r	a15, .LCPI1_4
	mov.n	a13, a8
	bltu	a14, a15, .LBB1_88
	mov.n	a13, a12
.LBB1_88:
	and	a9, a13, a9
	or	a9, a11, a9
	beqi	a9, 1, .LBB1_89
	j	.LBB1_143
.LBB1_89:
	l32i.n	a9, a10, 32
	movi.n	a11, 0
	mov.n	a12, a8
	beq	a9, a11, .LBB1_91
	mov.n	a12, a11
.LBB1_91:
	l32i.n	a10, a10, 36
	sub	a13, a10, a12
	l32r	a14, .LCPI1_1
	mov.n	a15, a8
	bgeu	a13, a14, .LBB1_92
	j	.LBB1_152
.LBB1_92:
	mov.n	a15, a11
	mov.n	a12, a8
	bne	a9, a11, .LBB1_93
	j	.LBB1_153
.LBB1_93:
	beq	a13, a14, .LBB1_95
.LBB1_94:
	mov.n	a12, a15
.LBB1_95:
	l32r	a13, .LCPI1_0
	and	a13, a10, a13
	or	a9, a9, a13
	mov.n	a14, a8
	beq	a9, a11, .LBB1_97
	mov.n	a14, a11
.LBB1_97:
	mov.n	a9, a8
	l32i	a15, a1, 64
	blt	a15, a10, .LBB1_99
	mov.n	a9, a11
.LBB1_99:
	or	a10, a14, a12
	l32r	a12, .LCPI1_3
	add.n	a13, a13, a12
	l32r	a14, .LCPI1_4
	mov.n	a12, a8
	bltu	a13, a14, .LBB1_101
	mov.n	a12, a11
.LBB1_101:
	and	a9, a12, a9
	or	a9, a10, a9
	l32i.n	a12, a1, 32
	l32i.n	a6, a1, 48
	l32i.n	a10, a1, 16
	l32i.n	a15, a1, 4
	l32i.n	a7, a1, 0
	beqi	a9, 1, .LBB1_102
	j	.LBB1_143
.LBB1_102:
	mov.n	a3, a10
	l32i.n	a14, a1, 36
	l32i.n	a10, a14, 48
	movi.n	a9, 1
	mov.n	a8, a9
	l32i.n	a11, a1, 60
	bnez	a10, .LBB1_119
	mov.n	a4, a7
	_slli	a10, a11, 3
	movi.n	a8, 0
	l32i.n	a11, a1, 52
.LBB1_104:
	beqz	a10, .LBB1_117
	addi	a10, a10, -8
	addi.n	a7, a11, 8
	l32i.n	a13, a11, 0
	mov.n	a11, a7
	bnei	a13, 1, .LBB1_104
	addi	a8, a7, -4
	l32i.n	a10, a8, 0
	movi.n	a8, 1
	j	.LBB1_118
.LBB1_107:
	mov.n	a9, a8
	beq	a7, a15, .LBB1_108
	j	.LBB1_13
.LBB1_108:
	mov.n	a9, a15
	mov.n	a13, a9
	beq	a6, a2, .LBB1_109
	j	.LBB1_14
.LBB1_109:
	mov.n	a2, a8
	l32i.n	a11, a1, 44
	bge	a11, a15, .LBB1_110
	j	.LBB1_15
.LBB1_110:
	mov.n	a2, a15
	or	a11, a7, a12
	mov.n	a6, a8
	beq	a11, a15, .LBB1_154
	j	.LBB1_16
.LBB1_154:
	j	.LBB1_17
.LBB1_111:
	or	a2, a6, a2
	mov.n	a6, a8
	bge	a13, a12, .LBB1_112
	j	.LBB1_19
.LBB1_112:
	mov.n	a6, a15
	or	a11, a2, a11
	beq	a12, a13, .LBB1_155
	j	.LBB1_20
.LBB1_155:
	j	.LBB1_21
.LBB1_113:
	mov.n	a9, a8
	beq	a6, a12, .LBB1_114
	j	.LBB1_29
.LBB1_114:
	mov.n	a9, a12
	beq	a13, a15, .LBB1_156
	j	.LBB1_30
.LBB1_156:
	j	.LBB1_31
.LBB1_115:
	mov.n	a9, a13
	beq	a7, a8, .LBB1_116
	j	.LBB1_42
.LBB1_116:
	mov.n	a9, a8
	beq	a12, a15, .LBB1_157
	j	.LBB1_43
.LBB1_157:
	j	.LBB1_44
.LBB1_117:
.LBB1_118:
	s32i.n	a10, a14, 52
	s32i.n	a8, a14, 48
	mov.n	a7, a4
.LBB1_119:
	mov.n	a11, a3
	s32i	a11, a14, 120
	l32i	a10, a1, 64
	s32i	a10, a14, 116
	s32i.n	a5, a14, 36
	s32i.n	a9, a14, 32
	movi.n	a10, 0
	l32i.n	a9, a1, 56
	bne	a9, a10, .LBB1_121
	l32i.n	a9, a1, 24
	j	.LBB1_122
.LBB1_121:
	l32i.n	a9, a1, 24
	min	a9, a9, a7
.LBB1_122:
	l32i.n	a7, a1, 12
	mov.n	a4, a9
	s32i	a9, a14, 124
	l32i	a9, a1, 64
	beq	a2, a9, .LBB1_124
	mov.n	a9, a2
	j	.LBB1_125
.LBB1_124:
	movi.n	a9, 4
.LBB1_125:
	bnei	a9, 4, .LBB1_127
	l32i.n	a9, a14, 52
	mov.n	a10, a8
	j	.LBB1_133
.LBB1_127:
	l32r	a9, .LCPI1_5
	addx4	a9, a2, a9
	l32i.n	a13, a9, 0
	jx	a13
.LBB1_128:
	movi.n	a9, 0
	max	a11, a15, a9
	bge	a4, a11, .LBB1_130
.LBB1_129:
	mov.n	a9, a4
	mov.n	a11, a9
	bltz	a9, .LBB1_132
.LBB1_130:
	l32i.n	a13, a1, 60
	bgeu	a11, a13, .LBB1_133
	l32i.n	a9, a1, 52
	addx8	a10, a11, a9
	l32i.n	a9, a10, 4
	l32i.n	a10, a10, 0
	j	.LBB1_133
.LBB1_132:
.LBB1_133:
	s32i.n	a9, a14, 60
	s32i.n	a10, a14, 56
	l32i	a11, a14, 64
	bnei	a11, -1, .LBB1_142
	l32i	a11, a14, 100
	l32i	a13, a14, 96
	or	a11, a13, a11
	bnez	a11, .LBB1_142
	beqz	a10, .LBB1_139
	beqz	a8, .LBB1_140
	l32i.n	a8, a14, 52
	bne	a9, a8, .LBB1_140
.LBB1_138:
	l32i.n	a13, a1, 28
	l32i.n	a8, a13, 4
	l32i.n	a9, a13, 12
	s32i.n	a9, a14, 12
	s32i.n	a8, a14, 4
	l32i.n	a8, a13, 0
	l32i.n	a9, a13, 8
	s32i.n	a9, a14, 8
	s32i.n	a8, a14, 0
	l32i.n	a10, a13, 28
	l32i.n	a11, a13, 24
	l32i.n	a8, a13, 20
	l32i.n	a9, a13, 16
	j	.LBB1_141
.LBB1_139:
	beqz	a8, .LBB1_138
.LBB1_140:
	s32i.n	a6, a14, 8
	movi.n	a8, 0
	s32i.n	a8, a14, 4
	movi.n	a9, 1
	s32i.n	a9, a14, 0
	s32i.n	a7, a14, 12
	l32i.n	a11, a1, 8
	l32i.n	a10, a1, 40
.LBB1_141:
	s32i.n	a11, a14, 24
	s32i.n	a9, a14, 16
	s32i.n	a10, a14, 28
	s32i.n	a8, a14, 20
.LBB1_142:
	l32i.n	a9, a1, 28
	l32i.n	a8, a1, 8
	s32i.n	a8, a9, 24
	movi.n	a8, 1
	s32i.n	a8, a9, 16
	s32i.n	a6, a9, 8
	s32i.n	a8, a9, 0
	movi.n	a10, 0
	s32i.n	a10, a9, 20
	s32i.n	a10, a9, 4
	l32i.n	a11, a1, 40
	s32i.n	a11, a9, 28
	s32i.n	a7, a9, 12
	l32i.n	a9, a1, 20
	s32i	a9, a14, 64
	l32i	a9, a1, 64
	s32i	a9, a14, 72
	s32i	a8, a14, 68
	l32r	a11, .LCPI1_6
	l32r	a8, .LCPI1_7
	l32i.n	a13, a1, 44
	mov.n	a5, a14
	callx8	a8
	mov.n	a7, a10
	mov.n	a6, a11
	sub	a8, a4, a3
	addi.n	a10, a8, 1
	l32r	a8, .LCPI1_8
	callx8	a8
	mov.n	a12, a10
	mov.n	a13, a11
	l32r	a8, .LCPI1_9
	mov.n	a10, a7
	mov.n	a11, a6
	callx8	a8
	s32i	a10, a5, 88
	s32i	a11, a5, 92
	s32i	a10, a5, 80
	s32i	a11, a5, 84
	movi	a8, 255
.LBB1_143:
	mov.n	a2, a8
	retw.n
.LBB1_144:
	mov.n	a9, a8
	beq	a14, a13, .LBB1_145
	j	.LBB1_64
.LBB1_145:
	mov.n	a9, a13
	mov.n	a6, a9
	beq	a15, a3, .LBB1_146
	j	.LBB1_65
.LBB1_146:
	mov.n	a15, a8
	bge	a4, a13, .LBB1_147
	j	.LBB1_66
.LBB1_147:
	mov.n	a15, a13
	or	a7, a14, a12
	mov.n	a4, a8
	beq	a7, a13, .LBB1_158
	j	.LBB1_67
.LBB1_158:
	j	.LBB1_68
.LBB1_148:
	or	a4, a4, a7
	mov.n	a7, a8
	bge	a6, a12, .LBB1_149
	j	.LBB1_70
.LBB1_149:
	mov.n	a7, a13
	or	a14, a4, a14
	beq	a12, a6, .LBB1_159
	j	.LBB1_71
.LBB1_159:
	j	.LBB1_72
.LBB1_150:
	mov.n	a13, a8
	beq	a9, a12, .LBB1_151
	j	.LBB1_80
.LBB1_151:
	mov.n	a13, a12
	beq	a14, a15, .LBB1_160
	j	.LBB1_81
.LBB1_160:
	j	.LBB1_82
.LBB1_152:
	mov.n	a12, a8
	beq	a9, a11, .LBB1_153
	j	.LBB1_93
.LBB1_153:
	mov.n	a12, a11
	beq	a13, a14, .LBB1_161
	j	.LBB1_94
.LBB1_161:
	j	.LBB1_95
.Lfunc_end1:
	.size	_RINvMNtCsjJ35ykBksse_12wanted_round14tile_animationNtB3_8Animator4playNtCscOoUn4wAgGm_27wanted_tile_animation_check7SurfaceEB18_, .Lfunc_end1-_RINvMNtCsjJ35ykBksse_12wanted_round14tile_animationNtB3_8Animator4playNtCscOoUn4wAgGm_27wanted_tile_animation_check7SurfaceEB18_
	.section	.rodata._RINvMNtCsjJ35ykBksse_12wanted_round14tile_animationNtB3_8Animator4playNtCscOoUn4wAgGm_27wanted_tile_animation_check7SurfaceEB18_,"a",@progbits
	.p2align	2, 0x0
.LJTI1_0:
	.word	.LBB1_129
	.word	.LBB1_130
	.word	.LBB1_133
	.word	.LBB1_128

	.section	.text.wanted_tile_bytes,"ax",@progbits
	.global	wanted_tile_bytes
	.p2align	2
	.type	wanted_tile_bytes,@function
wanted_tile_bytes:
	entry	a1, 32
	movi	a2, 264
	retw.n
.Lfunc_end2:
	.size	wanted_tile_bytes, .Lfunc_end2-wanted_tile_bytes

	.literal_position
	.literal .LCPI3_0, 2146435072
	.literal .LCPI3_1, .Lanon.856661ce62593ca8a461028fece08367.3
	.literal .LCPI3_2, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.section	.text.wanted_tile_bytes,"ax",@progbits
	.section	.text.wanted_tile_cancel,"ax",@progbits
	.global	wanted_tile_cancel
	.p2align	2
	.type	wanted_tile_cancel,@function
wanted_tile_cancel:
	entry	a1, 32
	mov.n	a8, a2
	l32i	a10, a8, 256
	movi.n	a2, 0
	beqi	a10, 8, .LBB3_5
	mov.n	a9, a3
	l32i	a3, a8, 260
	beqi	a3, -1, .LBB3_5
	l32r	a11, .LCPI3_0
	s32i	a11, a8, 84
	s32i	a2, a8, 80
	l32i.n	a11, a8, 32
	bnei	a11, 1, .LBB3_6
	l32i.n	a11, a8, 36
	bgeu	a11, a4, .LBB3_5
	movi.n	a12, 56
	mull	a11, a11, a12
	add.n	a9, a9, a11
	l8ui	a9, a9, 53
	beqz	a9, .LBB3_6
.LBB3_5:
	retw.n
.LBB3_6:
	l32i.n	a9, a8, 56
	l32i.n	a11, a8, 60
	s32i.n	a11, a5, 36
	s32i.n	a9, a5, 32
	l32i.n	a9, a8, 12
	l32i.n	a11, a8, 4
	s32i.n	a11, a5, 4
	s32i.n	a9, a5, 12
	l32i.n	a9, a8, 0
	l32i.n	a11, a8, 8
	s32i.n	a11, a5, 8
	s32i.n	a9, a5, 0
	l32i.n	a9, a8, 28
	l32i.n	a11, a8, 20
	s32i.n	a11, a5, 20
	s32i.n	a9, a5, 28
	l32i.n	a9, a8, 16
	l32i.n	a11, a8, 24
	s32i.n	a11, a5, 24
	s32i.n	a9, a5, 16
	s32i	a2, a8, 100
	addi.n	a9, a3, 1
	s32i	a9, a8, 260
	movi.n	a9, -1
	s32i	a9, a8, 108
	s32i	a2, a8, 96
	s32i.n	a2, a8, 32
	s32i.n	a2, a8, 40
	movi.n	a9, 7
	bltu	a9, a10, .LBB3_8
	_slli	a9, a10, 4
	add.n	a9, a8, a9
	s8i	a2, a9, 140
	s32i	a3, a9, 136
	movi.n	a10, 2
	s32i	a10, a9, 128
	l32i	a9, a8, 256
	addi.n	a9, a9, 1
	s32i	a9, a8, 256
	movi.n	a2, 1
	retw.n
.LBB3_8:
	movi.n	a11, 8
	l32r	a12, .LCPI3_1
	l32r	a8, .LCPI3_2
	callx8	a8
.Lfunc_end3:
	.size	wanted_tile_cancel, .Lfunc_end3-wanted_tile_cancel

	.section	.text.wanted_tile_new,"ax",@progbits
	.global	wanted_tile_new
	.p2align	2
	.type	wanted_tile_new,@function
wanted_tile_new:
	entry	a1, 64
	l32i.n	a10, a3, 32
	l32i.n	a11, a3, 36
	movi.n	a8, 0
	s32i.n	a8, a1, 24
	s32i.n	a8, a1, 20
	s32i.n	a8, a1, 16
	s32i.n	a8, a1, 12
	s32i.n	a8, a1, 8
	s32i.n	a8, a1, 4
	s32i.n	a8, a2, 20
	s32i.n	a8, a2, 16
	s32i.n	a8, a2, 4
	s32i.n	a8, a2, 0
	movi.n	a9, -1
	s32i	a9, a2, 72
	s32i	a9, a2, 64
	s32i.n	a8, a2, 56
	s32i.n	a11, a2, 52
	s32i.n	a10, a2, 48
	s32i.n	a8, a2, 40
	s32i.n	a8, a2, 32
	l32i.n	a10, a1, 0
	s32i	a10, a2, 76
	l32i.n	a10, a1, 4
	s32i	a10, a2, 80
	l32i.n	a10, a1, 8
	s32i	a10, a2, 84
	l32i.n	a10, a1, 12
	s32i	a10, a2, 88
	l32i.n	a10, a1, 16
	s32i	a10, a2, 92
	l32i.n	a10, a1, 20
	s32i	a10, a2, 96
	l32i.n	a10, a1, 24
	s32i	a10, a2, 100
	movi.n	a10, 1
	s32i	a10, a2, 260
	s32i	a8, a2, 256
	s32i	a9, a2, 240
	s32i	a9, a2, 224
	s32i	a9, a2, 208
	s32i	a9, a2, 192
	s32i	a9, a2, 176
	s32i	a9, a2, 160
	s32i	a9, a2, 144
	s32i	a9, a2, 128
	s32i	a8, a2, 124
	s32i	a8, a2, 120
	s32i	a9, a2, 116
	s32i	a9, a2, 108
	retw.n
.Lfunc_end4:
	.size	wanted_tile_new, .Lfunc_end4-wanted_tile_new

	.literal_position
	.literal .LCPI5_0, .Lanon.856661ce62593ca8a461028fece08367.1
	.literal .LCPI5_1, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI5_2, _RINvMNtCsjJ35ykBksse_12wanted_round14tile_animationNtB3_8Animator4playNtCscOoUn4wAgGm_27wanted_tile_animation_check7SurfaceEB18_
	.literal .LCPI5_3, .Lanon.856661ce62593ca8a461028fece08367.2
	.literal .LCPI5_4, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.section	.text.wanted_tile_new,"ax",@progbits
	.section	.text.wanted_tile_next,"ax",@progbits
	.global	wanted_tile_next
	.p2align	2
	.type	wanted_tile_next,@function
wanted_tile_next:
	entry	a1, 48
	l32i	a9, a2, 256
	movi.n	a8, 0
	beqz	a9, .LBB5_23
	addi.n	a10, a9, -1
	movi.n	a11, 8
	bgeu	a11, a9, .LBB5_2
	j	.LBB5_28
.LBB5_2:
	_slli	a9, a10, 4
	add.n	a9, a2, a9
	l32i	a12, a9, 128
	bnei	a12, -1, .LBB5_3
	j	.LBB5_23
.LBB5_3:
	movi	a10, 128
	add.n	a9, a9, a10
	l32i.n	a10, a9, 8
	beq	a10, a6, .LBB5_4
	j	.LBB5_23
.LBB5_4:
	s32i.n	a4, a1, 0
	s32i.n	a5, a1, 4
	l32i	a11, a2, 72
	l8ui	a13, a9, 12
	l32i.n	a10, a9, 4
	l32i	a4, a2, 68
	movi	a6, 255
	movi.n	a5, 1
	movi.n	a14, 4
	movi.n	a15, -1
	s32i.n	a15, a1, 8
	movi.n	a15, 19
	j	.LBB5_8
.LBB5_5:
	l32i	a12, a2, 64
	l32i.n	a13, a1, 8
	s32i	a13, a2, 64
	mov.n	a7, a4
	beqi	a12, -1, .LBB5_14
.LBB5_6:
	and	a12, a12, a5
	mov.n	a13, a5
	beqz	a12, .LBB5_22
.LBB5_7:
	l32i.n	a12, a9, 0
	bnei	a12, -1, .LBB5_8
	j	.LBB5_27
.LBB5_8:
	and	a13, a13, a6
	beqz	a13, .LBB5_12
	bnei	a13, 1, .LBB5_15
	movi.n	a13, 2
	s8i	a13, a9, 12
	bnei	a12, 2, .LBB5_7
	movi.n	a12, -1
	s32i	a12, a2, 72
	movi.n	a7, 1
	and	a7, a11, a7
	mov.n	a11, a12
	bnez	a7, .LBB5_7
	j	.LBB5_24
.LBB5_12:
	s8i	a5, a9, 12
	bltu	a14, a12, .LBB5_5
	ssl	a12
	sll	a13, a5
	and	a13, a13, a15
	mov.n	a7, a10
	bnez	a13, .LBB5_6
	j	.LBB5_5
.LBB5_14:
	mov.n	a13, a5
	j	.LBB5_7
.LBB5_15:
	bnei	a13, 2, .LBB5_23
	l32i.n	a10, a1, 8
	s32i.n	a10, a9, 0
	l32i	a9, a2, 256
	addi.n	a9, a9, -1
	s32i	a9, a2, 256
	bnei	a12, 3, .LBB5_21
	l32i	a9, a2, 100
	l32i	a10, a2, 96
	and	a11, a10, a9
	mov.n	a7, a8
	beqi	a11, -1, .LBB5_22
	addi.n	a10, a10, 1
	s32i	a10, a2, 96
	movi.n	a8, 0
	bne	a10, a8, .LBB5_20
	movi.n	a8, 1
.LBB5_20:
	add.n	a8, a9, a8
	s32i	a8, a2, 100
	l32i	a8, a2, 64
	beqi	a8, -1, .LBB5_25
.LBB5_21:
	l32i.n	a7, a1, 8
.LBB5_22:
	mov.n	a2, a7
	retw.n
.LBB5_23:
	mov.n	a7, a8
	mov.n	a2, a7
	retw.n
.LBB5_24:
	l32i	a7, a2, 76
	mov.n	a2, a7
	retw.n
.LBB5_25:
	l32i.n	a8, a2, 32
	movi.n	a7, 0
	bnei	a8, 1, .LBB5_22
	l32i.n	a13, a2, 36
	movi.n	a14, 1
	l32r	a8, .LCPI5_2
	mov.n	a10, a2
	mov.n	a11, a3
	l32i.n	a12, a1, 0
	l32i.n	a15, a1, 4
	callx8	a8
	and	a8, a10, a6
	bne	a8, a6, .LBB5_22
	j	.LBB5_21
.LBB5_27:
	l32r	a10, .LCPI5_3
	l32r	a8, .LCPI5_4
	callx8	a8
.LBB5_28:
	l32r	a12, .LCPI5_0
	l32r	a8, .LCPI5_1
	callx8	a8
.Lfunc_end5:
	.size	wanted_tile_next, .Lfunc_end5-wanted_tile_next

	.literal_position
	.literal .LCPI6_0, _RINvMNtCsjJ35ykBksse_12wanted_round14tile_animationNtB3_8Animator4playNtCscOoUn4wAgGm_27wanted_tile_animation_check7SurfaceEB18_
	.section	.text.wanted_tile_next,"ax",@progbits
	.section	.text.wanted_tile_play,"ax",@progbits
	.global	wanted_tile_play
	.p2align	2
	.type	wanted_tile_play,@function
wanted_tile_play:
	entry	a1, 32
	mov.n	a13, a6
	mov.n	a15, a5
	mov.n	a12, a4
	mov.n	a11, a3
	mov.n	a10, a2
	movi.n	a2, 0
	l32r	a8, .LCPI6_0
	mov.n	a14, a2
	callx8	a8
	movi	a8, 255
	and	a9, a10, a8
	bne	a9, a8, .LBB6_2
	movi.n	a2, 1
.LBB6_2:
	retw.n
.Lfunc_end6:
	.size	wanted_tile_play, .Lfunc_end6-wanted_tile_play

	.section	.text.wanted_tile_snapshot_bytes,"ax",@progbits
	.global	wanted_tile_snapshot_bytes
	.p2align	2
	.type	wanted_tile_snapshot_bytes,@function
wanted_tile_snapshot_bytes:
	entry	a1, 32
	movi	a2, 128
	retw.n
.Lfunc_end7:
	.size	wanted_tile_snapshot_bytes, .Lfunc_end7-wanted_tile_snapshot_bytes

	.literal_position
	.literal .LCPI8_0, .Lanon.856661ce62593ca8a461028fece08367.3
	.literal .LCPI8_1, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.section	.text.wanted_tile_snapshot_bytes,"ax",@progbits
	.section	.text.wanted_tile_stop,"ax",@progbits
	.global	wanted_tile_stop
	.p2align	2
	.type	wanted_tile_stop,@function
wanted_tile_stop:
	entry	a1, 32
	l32i.n	a8, a2, 32
	beqz	a8, .LBB8_4
	l32i.n	a8, a2, 36
	bgeu	a8, a4, .LBB8_8
	movi.n	a9, 56
	mull	a8, a8, a9
	add.n	a8, a3, a8
	movi.n	a9, 0
	s8i	a9, a8, 52
	movi.n	a8, 2
	s32i	a8, a2, 76
	s32i	a9, a2, 72
	movi.n	a8, 1
	s32i.n	a8, a2, 40
	l32i	a9, a2, 124
	s32i.n	a9, a2, 44
.LBB8_3:
	mov.n	a2, a8
	retw.n
.LBB8_4:
	l32i	a10, a2, 256
	movi.n	a8, 0
	beqi	a10, 8, .LBB8_3
	l32i	a9, a2, 260
	beqi	a9, -1, .LBB8_3
	addi.n	a8, a9, 1
	s32i	a8, a2, 260
	movi.n	a8, 7
	bltu	a8, a10, .LBB8_9
	_slli	a8, a10, 4
	add.n	a8, a2, a8
	movi.n	a10, 0
	s8i	a10, a8, 140
	s32i	a9, a8, 136
	movi.n	a9, 2
	s32i	a9, a8, 132
	s32i	a10, a8, 128
	l32i	a8, a2, 256
	addi.n	a8, a8, 1
	s32i	a8, a2, 256
	movi.n	a8, 1
	mov.n	a2, a8
	retw.n
.LBB8_8:
	movi.n	a8, 0
	mov.n	a2, a8
	retw.n
.LBB8_9:
	movi.n	a11, 8
	l32r	a12, .LCPI8_0
	l32r	a8, .LCPI8_1
	callx8	a8
.Lfunc_end8:
	.size	wanted_tile_stop, .Lfunc_end8-wanted_tile_stop

	.literal_position
	.literal .LCPI9_0, 2147483647
	.literal .LCPI9_1, 1048575
	.literal .LCPI9_2, 2146435072
	.literal .LCPI9_3, -1048576
	.literal .LCPI9_4, 2145386496
	.literal .LCPI9_5, __subdf3
	.literal .LCPI9_6, __divdf3
	.literal .LCPI9_7, 1072693248
	.literal .LCPI9_8, __subdf3
	.literal .LCPI9_9, __gedf2
	.literal .LCPI9_10, __subdf3
	.literal .LCPI9_11, __floatsidf
	.literal .LCPI9_12, __muldf3
	.literal .LCPI9_13, __floatsidf
	.literal .LCPI9_14, __muldf3
	.literal .LCPI9_15, __adddf3
	.literal .LCPI9_16, -1042284544
	.literal .LCPI9_17, __gedf2
	.literal .LCPI9_18, __fixdfsi
	.literal .LCPI9_19, -2147483648
	.literal .LCPI9_20, -4194304
	.literal .LCPI9_21, 1105199103
	.literal .LCPI9_22, __gtdf2
	.literal .LCPI9_23, __unorddf2
	.literal .LCPI9_24, __gedf2
	.literal .LCPI9_25, _RINvMNtCsjJ35ykBksse_12wanted_round14tile_animationNtB3_8Animator12reset_fieldsNtCscOoUn4wAgGm_27wanted_tile_animation_check7SurfaceEB1h_
	.literal .LCPI9_26, .Lanon.856661ce62593ca8a461028fece08367.3
	.literal .LCPI9_27, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.section	.text.wanted_tile_stop,"ax",@progbits
	.section	.text.wanted_tile_update,"ax",@progbits
	.global	wanted_tile_update
	.p2align	2
	.type	wanted_tile_update,@function
wanted_tile_update:
	entry	a1, 80
	mov.n	a13, a7
	mov.n	a12, a6
	s32i.n	a5, a1, 44
	mov.n	a6, a2
	movi.n	a8, 1
	movi.n	a2, 0
	mov.n	a10, a8
	beq	a12, a2, .LBB9_2
	mov.n	a10, a2
.LBB9_2:
	l32r	a9, .LCPI9_0
	and	a9, a13, a9
	sub	a11, a9, a10
	l32r	a15, .LCPI9_1
	mov.n	a7, a8
	bltu	a11, a15, .LBB9_6
	mov.n	a7, a2
	mov.n	a10, a8
	beq	a12, a2, .LBB9_7
.LBB9_4:
	mov.n	a14, a10
	beq	a11, a15, .LBB9_8
.LBB9_5:
	mov.n	a14, a7
	mov.n	a11, a8
	bge	a13, a2, .LBB9_9
	j	.LBB9_10
.LBB9_6:
	mov.n	a10, a8
	bne	a12, a2, .LBB9_4
.LBB9_7:
	mov.n	a10, a2
	mov.n	a14, a10
	bne	a11, a15, .LBB9_5
.LBB9_8:
	mov.n	a11, a8
	blt	a13, a2, .LBB9_10
.LBB9_9:
	mov.n	a11, a2
.LBB9_10:
	l32r	a15, .LCPI9_2
	xor	a7, a9, a15
	or	a5, a12, a7
	mov.n	a7, a8
	bne	a5, a2, .LBB9_11
	j	.LBB9_27
.LBB9_11:
	mov.n	a7, a2
	and	a5, a14, a11
	mov.n	a14, a8
	blt	a15, a9, .LBB9_12
	j	.LBB9_28
.LBB9_12:
	or	a7, a5, a7
	beq	a9, a15, .LBB9_14
.LBB9_13:
	mov.n	a10, a14
.LBB9_14:
	or	a10, a7, a10
	l32r	a14, .LCPI9_3
	add.n	a9, a9, a14
	l32r	a14, .LCPI9_4
	bltu	a9, a14, .LBB9_16
	mov.n	a8, a2
.LBB9_16:
	and	a8, a8, a11
	or	a8, a10, a8
	bnez	a8, .LBB9_51
	s32i.n	a4, a1, 40
	s32i.n	a3, a1, 36
	l32i	a4, a6, 256
	bnei	a4, 8, .LBB9_18
	j	.LBB9_51
.LBB9_18:
	l32i	a7, a6, 260
	bnei	a7, -1, .LBB9_19
	j	.LBB9_51
.LBB9_19:
	l32i.n	a8, a6, 32
	beqi	a8, 1, .LBB9_20
	j	.LBB9_51
.LBB9_20:
	l32i.n	a8, a6, 36
	s32i.n	a8, a1, 28
	l32i.n	a9, a1, 40
	bltu	a8, a9, .LBB9_21
	j	.LBB9_61
.LBB9_21:
	l32i	a10, a6, 80
	l32i	a11, a6, 84
	l32r	a8, .LCPI9_5
	callx8	a8
	s32i	a10, a6, 80
	s32i	a11, a6, 84
	l32i	a12, a6, 88
	l32i	a13, a6, 92
	l32r	a8, .LCPI9_6
	callx8	a8
	mov.n	a12, a10
	mov.n	a13, a11
	movi.n	a5, 0
	l32r	a2, .LCPI9_7
	l32r	a8, .LCPI9_8
	mov.n	a10, a5
	mov.n	a11, a2
	callx8	a8
	mov.n	a3, a10
	l32r	a8, .LCPI9_9
	s32i.n	a11, a1, 20
	mov.n	a12, a5
	mov.n	a13, a2
	callx8	a8
	movi.n	a8, -1
	s32i.n	a3, a1, 8
	bge	a8, a10, .LBB9_23
	mov.n	a3, a5
.LBB9_23:
	l32i.n	a9, a1, 20
	s32i.n	a8, a1, 24
	s32i.n	a10, a1, 16
	bge	a8, a10, .LBB9_25
	mov.n	a9, a2
.LBB9_25:
	l32r	a8, .LCPI9_10
	mov.n	a10, a5
	mov.n	a11, a2
	mov.n	a12, a3
	mov.n	a13, a9
	s32i.n	a13, a1, 12
	callx8	a8
	mov.n	a2, a10
	s32i.n	a5, a1, 32
	mov.n	a5, a11
	l32i	a10, a6, 120
	l32r	a8, .LCPI9_11
	s32i.n	a10, a1, 4
	callx8	a8
	mov.n	a12, a10
	mov.n	a13, a11
	l32r	a8, .LCPI9_12
	mov.n	a10, a2
	mov.n	a11, a5
	callx8	a8
	mov.n	a5, a10
	mov.n	a2, a11
	l32i	a8, a6, 124
	s32i.n	a8, a1, 0
	addi.n	a10, a8, 1
	l32r	a8, .LCPI9_13
	callx8	a8
	mov.n	a12, a10
	mov.n	a13, a11
	l32r	a8, .LCPI9_14
	mov.n	a10, a3
	l32i.n	a11, a1, 12
	callx8	a8
	l32r	a8, .LCPI9_15
	mov.n	a12, a5
	mov.n	a13, a2
	callx8	a8
	mov.n	a2, a10
	mov.n	a5, a11
	l32r	a13, .LCPI9_16
	l32r	a8, .LCPI9_17
	l32i.n	a3, a1, 32
	mov.n	a12, a3
	callx8	a8
	s32i.n	a10, a1, 12
	l32r	a8, .LCPI9_18
	mov.n	a10, a2
	mov.n	a11, a5
	callx8	a8
	l32i.n	a8, a1, 12
	blt	a8, a3, .LBB9_29
	mov.n	a3, a10
	j	.LBB9_30
.LBB9_27:
	and	a5, a14, a11
	mov.n	a14, a8
	bge	a15, a9, .LBB9_28
	j	.LBB9_12
.LBB9_28:
	mov.n	a14, a2
	or	a7, a5, a7
	beq	a9, a15, .LBB9_63
	j	.LBB9_13
.LBB9_63:
	j	.LBB9_14
.LBB9_29:
	l32r	a3, .LCPI9_19
.LBB9_30:
	l32r	a12, .LCPI9_20
	l32r	a13, .LCPI9_21
	l32r	a8, .LCPI9_22
	mov.n	a10, a2
	mov.n	a11, a5
	callx8	a8
	l32i.n	a8, a1, 32
	bge	a8, a10, .LBB9_32
	l32r	a3, .LCPI9_0
.LBB9_32:
	l32r	a8, .LCPI9_23
	mov.n	a10, a2
	mov.n	a11, a5
	mov.n	a12, a2
	mov.n	a13, a5
	callx8	a8
	l32i.n	a11, a1, 32
	mov.n	a8, a11
	bne	a10, a11, .LBB9_35
	mov.n	a8, a3
	l32i.n	a9, a1, 24
	l32i.n	a10, a1, 16
	bge	a9, a10, .LBB9_36
.LBB9_34:
	movi.n	a11, 1
	l32i	a2, a6, 116
	bne	a8, a2, .LBB9_41
	j	.LBB9_37
.LBB9_35:
	l32i.n	a9, a1, 24
	l32i.n	a10, a1, 16
	blt	a9, a10, .LBB9_34
.LBB9_36:
	l32i	a2, a6, 116
	bne	a8, a2, .LBB9_41
.LBB9_37:
	movi.n	a8, 1
	and	a8, a11, a8
	beqz	a8, .LBB9_52
.LBB9_38:
	movi.n	a2, 0
	l32i.n	a9, a1, 28
	l32i.n	a8, a1, 40
	bltu	a9, a8, .LBB9_39
	j	.LBB9_51
.LBB9_39:
	movi.n	a8, 56
	mull	a8, a9, a8
	l32i.n	a11, a1, 36
	add.n	a8, a11, a8
	l8ui	a8, a8, 52
	beqz	a8, .LBB9_57
	movi.n	a8, 3
	j	.LBB9_59
.LBB9_41:
	l32i.n	a9, a1, 4
	max	a8, a9, a8
	l32i.n	a9, a1, 0
	min	a8, a9, a8
	mov.n	a3, a8
	s32i	a8, a6, 116
	movi.n	a5, 0
	l32r	a13, .LCPI9_7
	l32r	a8, .LCPI9_24
	l32i.n	a10, a1, 8
	l32i.n	a11, a1, 20
	mov.n	a12, a5
	callx8	a8
	l32i.n	a13, a1, 24
	movi.n	a9, 1
	mov.n	a8, a9
	blt	a13, a10, .LBB9_44
	mov.n	a8, a5
	l32i.n	a10, a6, 44
	l32i.n	a12, a1, 28
	bne	a10, a2, .LBB9_45
.LBB9_43:
	l32i	a11, a6, 108
	bnei	a11, -1, .LBB9_46
	j	.LBB9_49
.LBB9_44:
	l32i.n	a10, a6, 44
	l32i.n	a12, a1, 28
	beq	a10, a2, .LBB9_43
.LBB9_45:
	mov.n	a9, a5
	l32i	a11, a6, 108
	beqi	a11, -1, .LBB9_49
.LBB9_46:
	movi.n	a10, 1
	and	a11, a11, a10
	beqz	a11, .LBB9_49
	l32i	a11, a6, 112
	bne	a3, a11, .LBB9_49
	s32i	a13, a6, 108
	s32i.n	a10, a6, 32
	l32i	a12, a6, 104
	s32i.n	a12, a6, 36
.LBB9_49:
	movi.n	a2, 0
	l32i.n	a10, a1, 40
	bgeu	a12, a10, .LBB9_51
	movi.n	a10, 56
	mull	a10, a12, a10
	l32i.n	a11, a1, 36
	add.n	a10, a11, a10
	l8ui	a11, a10, 53
	beqz	a11, .LBB9_53
.LBB9_51:
	mov.n	a3, a7
	retw.n
.LBB9_52:
	movi.n	a2, 0
	mov.n	a3, a7
	retw.n
.LBB9_53:
	l32i.n	a11, a6, 40
	and	a9, a11, a9
	or	a11, a8, a9
	s32i.n	a12, a1, 28
	bltz	a3, .LBB9_37
	l32i.n	a8, a10, 20
	bltu	a3, a8, .LBB9_55
	j	.LBB9_37
.LBB9_55:
	l32i.n	a8, a10, 16
	addx8	a8, a3, a8
	l32i.n	a9, a8, 0
	beqi	a9, 1, .LBB9_56
	j	.LBB9_37
.LBB9_56:
	l32i.n	a8, a8, 4
	l32i.n	a9, a1, 44
	s32i.n	a8, a9, 36
	movi.n	a8, 1
	s32i.n	a8, a9, 32
	and	a8, a11, a8
	bnez	a8, .LBB9_38
	j	.LBB9_61
.LBB9_57:
	l32r	a8, .LCPI9_25
	mov.n	a10, a6
	l32i.n	a12, a1, 40
	l32i.n	a13, a1, 44
	callx8	a8
	movi	a8, 255
	and	a9, a10, a8
	bne	a9, a8, .LBB9_61
	l32i	a4, a6, 256
	l32i	a7, a6, 260
	movi.n	a8, 2
.LBB9_59:
	addi.n	a9, a7, 1
	s32i	a9, a6, 260
	movi.n	a9, 7
	bltu	a9, a4, .LBB9_62
	_slli	a9, a4, 4
	add.n	a9, a6, a9
	movi.n	a10, 0
	s8i	a10, a9, 140
	s32i	a7, a9, 136
	s32i	a8, a9, 128
	l32i	a8, a6, 256
	addi.n	a8, a8, 1
	s32i	a8, a6, 256
	movi.n	a2, 1
.LBB9_61:
	mov.n	a3, a7
	retw.n
.LBB9_62:
	movi.n	a11, 8
	l32r	a12, .LCPI9_26
	l32r	a8, .LCPI9_27
	mov.n	a10, a4
	callx8	a8
.Lfunc_end9:
	.size	wanted_tile_update, .Lfunc_end9-wanted_tile_update

	.type	.Lanon.856661ce62593ca8a461028fece08367.0,@object
	.section	.rodata.str1.1,"aMS",@progbits,1
.Lanon.856661ce62593ca8a461028fece08367.0:
	.asciz	"/Users/xyz/Documents/Codex/2026-11-26/i-want-to-make-a-simulator/outputs/wanted-round/src/tile_animation.rs"
	.size	.Lanon.856661ce62593ca8a461028fece08367.0, 108

	.type	.Lanon.856661ce62593ca8a461028fece08367.1,@object
	.section	.rodata..Lanon.856661ce62593ca8a461028fece08367.1,"a",@progbits
	.p2align	2, 0x0
.Lanon.856661ce62593ca8a461028fece08367.1:
	.word	.Lanon.856661ce62593ca8a461028fece08367.0
	.asciz	"k\000\000\000\242\001\000\000\033\000\000"
	.size	.Lanon.856661ce62593ca8a461028fece08367.1, 16

	.type	.Lanon.856661ce62593ca8a461028fece08367.2,@object
	.section	.rodata..Lanon.856661ce62593ca8a461028fece08367.2,"a",@progbits
	.p2align	2, 0x0
.Lanon.856661ce62593ca8a461028fece08367.2:
	.word	.Lanon.856661ce62593ca8a461028fece08367.0
	.asciz	"k\000\000\000\257\001\000\000+\000\000"
	.size	.Lanon.856661ce62593ca8a461028fece08367.2, 16

	.type	.Lanon.856661ce62593ca8a461028fece08367.3,@object
	.section	.rodata..Lanon.856661ce62593ca8a461028fece08367.3,"a",@progbits
	.p2align	2, 0x0
.Lanon.856661ce62593ca8a461028fece08367.3:
	.word	.Lanon.856661ce62593ca8a461028fece08367.0
	.asciz	"k\000\000\000\031\001\000\000\t\000\000"
	.size	.Lanon.856661ce62593ca8a461028fece08367.3, 16

	.ident	"rustc version 1.97.0-nightly (8ea53bcd7 2026-07-08) (1.97.0.0)"
	.section	".note.GNU-stack","",@progbits
