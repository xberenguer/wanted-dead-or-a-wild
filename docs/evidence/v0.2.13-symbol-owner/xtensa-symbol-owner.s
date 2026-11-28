	.file	"wanted_symbol_owner_check.cd1985fa5b849126-cgu.0"
	.section	.text._RINvMNtCsjJ35ykBksse_12wanted_round14tile_animationNtB3_8Animator12reset_fieldsNtCshBJVZGvD1wE_25wanted_symbol_owner_check7SurfaceEB1h_,"ax",@progbits
	.p2align	2
	.type	_RINvMNtCsjJ35ykBksse_12wanted_round14tile_animationNtB3_8Animator12reset_fieldsNtCshBJVZGvD1wE_25wanted_symbol_owner_check7SurfaceEB1h_,@function
_RINvMNtCsjJ35ykBksse_12wanted_round14tile_animationNtB3_8Animator12reset_fieldsNtCshBJVZGvD1wE_25wanted_symbol_owner_check7SurfaceEB1h_:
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
	.size	_RINvMNtCsjJ35ykBksse_12wanted_round14tile_animationNtB3_8Animator12reset_fieldsNtCshBJVZGvD1wE_25wanted_symbol_owner_check7SurfaceEB1h_, .Lfunc_end0-_RINvMNtCsjJ35ykBksse_12wanted_round14tile_animationNtB3_8Animator12reset_fieldsNtCshBJVZGvD1wE_25wanted_symbol_owner_check7SurfaceEB1h_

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
	.section	.text._RINvMNtCsjJ35ykBksse_12wanted_round14tile_animationNtB3_8Animator12reset_fieldsNtCshBJVZGvD1wE_25wanted_symbol_owner_check7SurfaceEB1h_,"ax",@progbits
	.section	.text._RINvMNtCsjJ35ykBksse_12wanted_round14tile_animationNtB3_8Animator4playNtCshBJVZGvD1wE_25wanted_symbol_owner_check7SurfaceEB18_,"ax",@progbits
	.p2align	2
	.type	_RINvMNtCsjJ35ykBksse_12wanted_round14tile_animationNtB3_8Animator4playNtCshBJVZGvD1wE_25wanted_symbol_owner_check7SurfaceEB18_,@function
_RINvMNtCsjJ35ykBksse_12wanted_round14tile_animationNtB3_8Animator4playNtCshBJVZGvD1wE_25wanted_symbol_owner_check7SurfaceEB18_:
	entry	a1, 112
	movi.n	a8, 1
	bltu	a5, a4, .LBB1_1
	j	.LBB1_144
.LBB1_1:
	movi.n	a9, 56
	mull	a10, a5, a9
	add.n	a11, a3, a10
	l8ui	a10, a11, 53
	movi.n	a14, 2
	beqz	a10, .LBB1_3
	mov.n	a8, a14
	mov.n	a2, a8
	retw.n
.LBB1_3:
	l32i.n	a12, a11, 0
	l32i.n	a13, a11, 20
	addi.n	a15, a13, -1
	mov.n	a10, a15
	bnei	a12, 1, .LBB1_5
	l32i.n	a10, a11, 4
.LBB1_5:
	bgei	a13, 1, .LBB1_6
	j	.LBB1_144
.LBB1_6:
	s32i.n	a14, a1, 48
	s32i	a12, a1, 64
	l32i	a12, a1, 112
	s32i.n	a12, a1, 60
	l32i.n	a12, a11, 16
	min	a10, a15, a10
	s32i	a10, a1, 68
	s32i.n	a13, a1, 56
	_slli	a10, a13, 3
	s32i.n	a12, a1, 52
.LBB1_7:
	beqz	a10, .LBB1_144
	addi	a10, a10, -8
	addi.n	a13, a12, 8
	l32i.n	a14, a12, 0
	mov.n	a12, a13
	beqz	a14, .LBB1_7
	s32i.n	a15, a1, 28
	s32i.n	a6, a1, 20
	s32i.n	a7, a1, 24
	s32i.n	a2, a1, 32
	l32i.n	a2, a11, 40
	movi.n	a8, 1
	movi.n	a14, 0
	mov.n	a10, a8
	beq	a2, a14, .LBB1_11
	mov.n	a10, a14
.LBB1_11:
	l32i.n	a13, a11, 44
	l32r	a12, .LCPI1_0
	s32i.n	a13, a1, 44
	and	a12, a13, a12
	sub	a7, a12, a10
	l32r	a6, .LCPI1_1
	mov.n	a15, a8
	bgeu	a7, a6, .LBB1_12
	j	.LBB1_107
.LBB1_12:
	mov.n	a15, a14
	mov.n	a10, a8
	bne	a2, a14, .LBB1_13
	j	.LBB1_108
.LBB1_13:
	mov.n	a13, a10
	bne	a7, a6, .LBB1_14
	j	.LBB1_109
.LBB1_14:
	mov.n	a13, a15
	mov.n	a6, a8
	l32i.n	a15, a1, 44
	blt	a15, a14, .LBB1_15
	j	.LBB1_110
.LBB1_15:
	or	a15, a2, a12
	mov.n	a7, a8
	beq	a15, a14, .LBB1_17
.LBB1_16:
	mov.n	a7, a14
.LBB1_17:
	s32i.n	a6, a1, 36
	and	a6, a13, a6
	l32r	a13, .LCPI1_2
	xor	a15, a12, a13
	s32i.n	a2, a1, 40
	or	a2, a2, a15
	mov.n	a15, a8
	bne	a2, a14, .LBB1_18
	j	.LBB1_111
.LBB1_18:
	mov.n	a15, a14
	or	a6, a7, a6
	mov.n	a7, a8
	blt	a13, a12, .LBB1_19
	j	.LBB1_112
.LBB1_19:
	or	a15, a6, a15
	l32i.n	a6, a1, 40
	beq	a12, a13, .LBB1_21
.LBB1_20:
	mov.n	a10, a7
.LBB1_21:
	or	a10, a15, a10
	l32r	a13, .LCPI1_3
	add.n	a13, a12, a13
	l32r	a15, .LCPI1_4
	mov.n	a12, a8
	bltu	a13, a15, .LBB1_23
	mov.n	a12, a14
.LBB1_23:
	l32i.n	a13, a1, 36
	and	a12, a12, a13
	or	a10, a10, a12
	bnez	a10, .LBB1_144
	l32i.n	a10, a11, 48
	movi.n	a12, 0
	max	a2, a10, a12
	l32i	a10, a1, 68
	bge	a10, a2, .LBB1_25
	j	.LBB1_144
.LBB1_25:
	l32i.n	a7, a11, 24
	mov.n	a10, a8
	beq	a7, a12, .LBB1_27
	mov.n	a10, a12
.LBB1_27:
	l32i.n	a13, a11, 28
	s32i	a13, a1, 68
	sub	a13, a13, a10
	l32r	a14, .LCPI1_1
	mov.n	a15, a8
	bgeu	a13, a14, .LBB1_28
	j	.LBB1_113
.LBB1_28:
	mov.n	a15, a12
	mov.n	a10, a8
	bne	a7, a12, .LBB1_29
	j	.LBB1_114
.LBB1_29:
	beq	a13, a14, .LBB1_31
.LBB1_30:
	mov.n	a10, a15
.LBB1_31:
	s32i.n	a2, a1, 12
	l32r	a13, .LCPI1_0
	l32i	a14, a1, 68
	and	a13, a14, a13
	or	a14, a7, a13
	mov.n	a15, a8
	beq	a14, a12, .LBB1_33
	mov.n	a15, a12
.LBB1_33:
	s32i.n	a7, a1, 8
	movi.n	a2, -1
	mov.n	a14, a8
	l32i	a7, a1, 68
	s32i.n	a2, a1, 36
	blt	a2, a7, .LBB1_35
	mov.n	a14, a12
.LBB1_35:
	or	a10, a15, a10
	l32r	a15, .LCPI1_3
	add.n	a15, a13, a15
	l32r	a7, .LCPI1_4
	mov.n	a13, a8
	bltu	a15, a7, .LBB1_37
	mov.n	a13, a12
.LBB1_37:
	and	a12, a13, a14
	or	a10, a10, a12
	beqi	a10, 1, .LBB1_38
	j	.LBB1_144
.LBB1_38:
	l32i.n	a7, a11, 32
	movi.n	a13, 1
	movi.n	a8, 0
	mov.n	a10, a13
	beq	a7, a8, .LBB1_40
	mov.n	a10, a8
.LBB1_40:
	l32i.n	a12, a11, 36
	s32i.n	a12, a1, 16
	sub	a12, a12, a10
	l32r	a14, .LCPI1_1
	mov.n	a15, a13
	bgeu	a12, a14, .LBB1_41
	j	.LBB1_115
.LBB1_41:
	mov.n	a15, a8
	mov.n	a10, a13
	bne	a7, a8, .LBB1_42
	j	.LBB1_116
.LBB1_42:
	beq	a12, a14, .LBB1_44
.LBB1_43:
	mov.n	a10, a15
.LBB1_44:
	l32r	a12, .LCPI1_0
	l32i.n	a14, a1, 16
	and	a12, a14, a12
	s32i.n	a7, a1, 4
	or	a14, a7, a12
	mov.n	a15, a13
	beq	a14, a8, .LBB1_46
	mov.n	a15, a8
.LBB1_46:
	mov.n	a14, a13
	l32i.n	a7, a1, 36
	l32i.n	a2, a1, 16
	blt	a7, a2, .LBB1_48
	mov.n	a14, a8
.LBB1_48:
	or	a10, a15, a10
	l32r	a15, .LCPI1_3
	add.n	a15, a12, a15
	l32r	a7, .LCPI1_4
	mov.n	a12, a13
	bltu	a15, a7, .LBB1_50
	mov.n	a12, a8
.LBB1_50:
	and	a8, a12, a14
	or	a8, a10, a8
	beqi	a8, 1, .LBB1_51
	j	.LBB1_117
.LBB1_51:
	l32i.n	a15, a11, 12
	l32i.n	a2, a11, 8
	l32i.n	a7, a11, 4
	l32i.n	a8, a1, 32
	l32i.n	a8, a8, 32
	l32i.n	a11, a1, 12
	beqi	a8, 1, .LBB1_52
	j	.LBB1_102
.LBB1_52:
	l32i.n	a8, a1, 32
	l32i.n	a8, a8, 36
	bltu	a8, a4, .LBB1_53
	j	.LBB1_117
.LBB1_53:
	mull	a8, a8, a9
	add.n	a9, a3, a8
	l8ui	a10, a9, 53
	l32i.n	a8, a1, 48
	bnez	a10, .LBB1_144
	l32i.n	a8, a9, 20
	addi.n	a11, a8, -1
	l32i.n	a10, a9, 0
	mov.n	a12, a11
	bnei	a10, 1, .LBB1_56
	l32i.n	a12, a9, 4
.LBB1_56:
	bgei	a8, 1, .LBB1_57
	j	.LBB1_117
.LBB1_57:
	l32i.n	a10, a9, 16
	min	a11, a11, a12
	_slli	a8, a8, 3
.LBB1_58:
	beqz	a8, .LBB1_117
	addi	a8, a8, -8
	addi.n	a12, a10, 8
	l32i.n	a14, a10, 0
	mov.n	a10, a12
	beqz	a14, .LBB1_58
	s32i.n	a7, a1, 0
	s32i.n	a15, a1, 48
	l32i.n	a14, a9, 40
	movi.n	a8, 1
	movi.n	a13, 0
	mov.n	a10, a8
	beq	a14, a13, .LBB1_62
	mov.n	a10, a13
.LBB1_62:
	l32i.n	a4, a9, 44
	l32r	a12, .LCPI1_0
	and	a12, a4, a12
	sub	a15, a12, a10
	l32r	a6, .LCPI1_1
	mov.n	a3, a8
	bgeu	a15, a6, .LBB1_63
	j	.LBB1_145
.LBB1_63:
	mov.n	a3, a13
	mov.n	a10, a8
	bne	a14, a13, .LBB1_64
	j	.LBB1_146
.LBB1_64:
	mov.n	a7, a10
	bne	a15, a6, .LBB1_65
	j	.LBB1_147
.LBB1_65:
	mov.n	a7, a3
	mov.n	a15, a8
	blt	a4, a13, .LBB1_66
	j	.LBB1_148
.LBB1_66:
	or	a4, a14, a12
	mov.n	a6, a8
	beq	a4, a13, .LBB1_68
.LBB1_67:
	mov.n	a6, a13
.LBB1_68:
	and	a4, a7, a15
	l32r	a7, .LCPI1_2
	xor	a3, a12, a7
	or	a3, a14, a3
	mov.n	a14, a8
	bne	a3, a13, .LBB1_69
	j	.LBB1_149
.LBB1_69:
	mov.n	a14, a13
	or	a4, a6, a4
	mov.n	a6, a8
	blt	a7, a12, .LBB1_70
	j	.LBB1_150
.LBB1_70:
	or	a14, a4, a14
	beq	a12, a7, .LBB1_72
.LBB1_71:
	mov.n	a10, a6
.LBB1_72:
	or	a10, a14, a10
	l32r	a14, .LCPI1_3
	add.n	a14, a12, a14
	l32r	a7, .LCPI1_4
	mov.n	a12, a8
	bltu	a14, a7, .LBB1_74
	mov.n	a12, a13
.LBB1_74:
	and	a12, a12, a15
	or	a10, a10, a12
	bnez	a10, .LBB1_144
	l32i.n	a10, a9, 48
	movi.n	a12, 0
	max	a10, a10, a12
	bge	a11, a10, .LBB1_76
	j	.LBB1_144
.LBB1_76:
	l32i.n	a10, a9, 24
	mov.n	a13, a8
	beq	a10, a12, .LBB1_78
	mov.n	a13, a12
.LBB1_78:
	l32i.n	a11, a9, 28
	sub	a14, a11, a13
	l32r	a15, .LCPI1_1
	mov.n	a7, a8
	bgeu	a14, a15, .LBB1_79
	j	.LBB1_151
.LBB1_79:
	mov.n	a7, a12
	mov.n	a13, a8
	bne	a10, a12, .LBB1_80
	j	.LBB1_152
.LBB1_80:
	beq	a14, a15, .LBB1_82
.LBB1_81:
	mov.n	a13, a7
.LBB1_82:
	l32r	a14, .LCPI1_0
	and	a14, a11, a14
	or	a10, a10, a14
	mov.n	a15, a8
	beq	a10, a12, .LBB1_84
	mov.n	a15, a12
.LBB1_84:
	mov.n	a10, a8
	l32i.n	a7, a1, 36
	blt	a7, a11, .LBB1_86
	mov.n	a10, a12
.LBB1_86:
	or	a11, a15, a13
	l32r	a13, .LCPI1_3
	add.n	a14, a14, a13
	l32r	a15, .LCPI1_4
	mov.n	a13, a8
	bltu	a14, a15, .LBB1_88
	mov.n	a13, a12
.LBB1_88:
	and	a10, a13, a10
	or	a10, a11, a10
	beqi	a10, 1, .LBB1_89
	j	.LBB1_144
.LBB1_89:
	l32i.n	a10, a9, 32
	movi.n	a11, 0
	mov.n	a12, a8
	beq	a10, a11, .LBB1_91
	mov.n	a12, a11
.LBB1_91:
	l32i.n	a9, a9, 36
	sub	a13, a9, a12
	l32r	a14, .LCPI1_1
	mov.n	a15, a8
	bgeu	a13, a14, .LBB1_92
	j	.LBB1_153
.LBB1_92:
	mov.n	a15, a11
	mov.n	a12, a8
	bne	a10, a11, .LBB1_93
	j	.LBB1_154
.LBB1_93:
	beq	a13, a14, .LBB1_95
.LBB1_94:
	mov.n	a12, a15
.LBB1_95:
	l32r	a13, .LCPI1_0
	and	a13, a9, a13
	or	a10, a10, a13
	mov.n	a14, a8
	beq	a10, a11, .LBB1_97
	mov.n	a14, a11
.LBB1_97:
	mov.n	a10, a8
	l32i.n	a15, a1, 36
	blt	a15, a9, .LBB1_99
	mov.n	a10, a11
.LBB1_99:
	or	a9, a14, a12
	l32r	a12, .LCPI1_3
	add.n	a13, a13, a12
	l32r	a14, .LCPI1_4
	mov.n	a12, a8
	bltu	a13, a14, .LBB1_101
	mov.n	a12, a11
.LBB1_101:
	and	a10, a12, a10
	or	a9, a9, a10
	l32i.n	a6, a1, 40
	l32i.n	a11, a1, 12
	l32i.n	a15, a1, 48
	l32i.n	a7, a1, 0
	beqi	a9, 1, .LBB1_102
	j	.LBB1_144
.LBB1_102:
	mov.n	a4, a7
	l32i.n	a14, a1, 32
	l32i.n	a10, a14, 48
	movi.n	a9, 1
	mov.n	a8, a9
	l32i.n	a7, a1, 8
	mov.n	a3, a11
	bnez	a10, .LBB1_120
	l32i.n	a8, a1, 56
	_slli	a10, a8, 3
	movi.n	a8, 0
	l32i.n	a11, a1, 52
.LBB1_104:
	beqz	a10, .LBB1_118
	addi	a10, a10, -8
	addi.n	a12, a11, 8
	l32i.n	a13, a11, 0
	mov.n	a11, a12
	bnei	a13, 1, .LBB1_104
	addi	a8, a12, -4
	l32i.n	a10, a8, 0
	movi.n	a8, 1
	j	.LBB1_119
.LBB1_107:
	mov.n	a10, a8
	beq	a2, a14, .LBB1_108
	j	.LBB1_13
.LBB1_108:
	mov.n	a10, a14
	mov.n	a13, a10
	beq	a7, a6, .LBB1_109
	j	.LBB1_14
.LBB1_109:
	mov.n	a6, a8
	l32i.n	a15, a1, 44
	bge	a15, a14, .LBB1_110
	j	.LBB1_15
.LBB1_110:
	mov.n	a6, a14
	or	a15, a2, a12
	mov.n	a7, a8
	beq	a15, a14, .LBB1_155
	j	.LBB1_16
.LBB1_155:
	j	.LBB1_17
.LBB1_111:
	or	a6, a7, a6
	mov.n	a7, a8
	bge	a13, a12, .LBB1_112
	j	.LBB1_19
.LBB1_112:
	mov.n	a7, a14
	or	a15, a6, a15
	l32i.n	a6, a1, 40
	beq	a12, a13, .LBB1_156
	j	.LBB1_20
.LBB1_156:
	j	.LBB1_21
.LBB1_113:
	mov.n	a10, a8
	beq	a7, a12, .LBB1_114
	j	.LBB1_29
.LBB1_114:
	mov.n	a10, a12
	beq	a13, a14, .LBB1_157
	j	.LBB1_30
.LBB1_157:
	j	.LBB1_31
.LBB1_115:
	mov.n	a10, a13
	beq	a7, a8, .LBB1_116
	j	.LBB1_42
.LBB1_116:
	mov.n	a10, a8
	beq	a12, a14, .LBB1_158
	j	.LBB1_43
.LBB1_158:
	j	.LBB1_44
.LBB1_117:
	mov.n	a8, a13
	mov.n	a2, a8
	retw.n
.LBB1_118:
.LBB1_119:
	s32i.n	a10, a14, 52
	s32i.n	a8, a14, 48
	mov.n	a11, a3
.LBB1_120:
	s32i	a11, a14, 120
	l32i.n	a10, a1, 36
	s32i	a10, a14, 116
	s32i.n	a5, a14, 36
	s32i.n	a9, a14, 32
	movi.n	a9, 0
	l32i	a10, a1, 64
	bne	a10, a9, .LBB1_122
	l32i.n	a10, a1, 28
	j	.LBB1_123
.LBB1_122:
	l32i.n	a10, a1, 28
	min	a10, a10, a4
.LBB1_123:
	l32i.n	a13, a1, 60
	mov.n	a4, a10
	s32i	a10, a14, 124
	l32i.n	a10, a1, 36
	beq	a2, a10, .LBB1_125
	mov.n	a10, a2
	j	.LBB1_126
.LBB1_125:
	movi.n	a10, 4
.LBB1_126:
	bnei	a10, 4, .LBB1_128
	l32i.n	a10, a14, 52
	mov.n	a9, a8
	j	.LBB1_134
.LBB1_128:
	l32r	a10, .LCPI1_5
	addx4	a10, a2, a10
	l32i.n	a12, a10, 0
	mov.n	a11, a3
	jx	a12
.LBB1_129:
	movi.n	a10, 0
	max	a11, a15, a10
	bge	a4, a11, .LBB1_131
.LBB1_130:
	mov.n	a10, a4
	mov.n	a11, a10
	bltz	a10, .LBB1_133
.LBB1_131:
	l32i.n	a12, a1, 56
	bgeu	a11, a12, .LBB1_134
	l32i.n	a9, a1, 52
	addx8	a9, a11, a9
	l32i.n	a10, a9, 4
	l32i.n	a9, a9, 0
	j	.LBB1_134
.LBB1_133:
.LBB1_134:
	s32i.n	a10, a14, 60
	s32i.n	a9, a14, 56
	l32i	a11, a14, 64
	bnei	a11, -1, .LBB1_143
	l32i	a11, a14, 100
	l32i	a12, a14, 96
	or	a11, a12, a11
	bnez	a11, .LBB1_143
	beqz	a9, .LBB1_140
	beqz	a8, .LBB1_141
	l32i.n	a8, a14, 52
	bne	a10, a8, .LBB1_141
.LBB1_139:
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
	j	.LBB1_142
.LBB1_140:
	beqz	a8, .LBB1_139
.LBB1_141:
	s32i.n	a7, a14, 8
	movi.n	a8, 0
	s32i.n	a8, a14, 4
	movi.n	a9, 1
	s32i.n	a9, a14, 0
	l32i	a10, a1, 68
	s32i.n	a10, a14, 12
	l32i.n	a11, a1, 4
	l32i.n	a10, a1, 16
.LBB1_142:
	s32i.n	a11, a14, 24
	s32i.n	a9, a14, 16
	s32i.n	a10, a14, 28
	s32i.n	a8, a14, 20
.LBB1_143:
	l32i.n	a8, a1, 4
	s32i.n	a8, a13, 24
	movi.n	a8, 1
	s32i.n	a8, a13, 16
	s32i.n	a7, a13, 8
	s32i.n	a8, a13, 0
	movi.n	a10, 0
	s32i.n	a10, a13, 20
	s32i.n	a10, a13, 4
	l32i.n	a8, a1, 16
	s32i.n	a8, a13, 28
	l32i	a8, a1, 68
	s32i.n	a8, a13, 12
	l32i.n	a8, a1, 20
	s32i	a8, a14, 64
	l32i.n	a8, a1, 36
	s32i	a8, a14, 72
	l32i.n	a8, a1, 24
	s32i	a8, a14, 68
	l32r	a11, .LCPI1_6
	l32r	a8, .LCPI1_7
	mov.n	a12, a6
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
.LBB1_144:
	mov.n	a2, a8
	retw.n
.LBB1_145:
	mov.n	a10, a8
	beq	a14, a13, .LBB1_146
	j	.LBB1_64
.LBB1_146:
	mov.n	a10, a13
	mov.n	a7, a10
	beq	a15, a6, .LBB1_147
	j	.LBB1_65
.LBB1_147:
	mov.n	a15, a8
	bge	a4, a13, .LBB1_148
	j	.LBB1_66
.LBB1_148:
	mov.n	a15, a13
	or	a4, a14, a12
	mov.n	a6, a8
	beq	a4, a13, .LBB1_159
	j	.LBB1_67
.LBB1_159:
	j	.LBB1_68
.LBB1_149:
	or	a4, a6, a4
	mov.n	a6, a8
	bge	a7, a12, .LBB1_150
	j	.LBB1_70
.LBB1_150:
	mov.n	a6, a13
	or	a14, a4, a14
	beq	a12, a7, .LBB1_160
	j	.LBB1_71
.LBB1_160:
	j	.LBB1_72
.LBB1_151:
	mov.n	a13, a8
	beq	a10, a12, .LBB1_152
	j	.LBB1_80
.LBB1_152:
	mov.n	a13, a12
	beq	a14, a15, .LBB1_161
	j	.LBB1_81
.LBB1_161:
	j	.LBB1_82
.LBB1_153:
	mov.n	a12, a8
	beq	a10, a11, .LBB1_154
	j	.LBB1_93
.LBB1_154:
	mov.n	a12, a11
	beq	a13, a14, .LBB1_162
	j	.LBB1_94
.LBB1_162:
	j	.LBB1_95
.Lfunc_end1:
	.size	_RINvMNtCsjJ35ykBksse_12wanted_round14tile_animationNtB3_8Animator4playNtCshBJVZGvD1wE_25wanted_symbol_owner_check7SurfaceEB18_, .Lfunc_end1-_RINvMNtCsjJ35ykBksse_12wanted_round14tile_animationNtB3_8Animator4playNtCshBJVZGvD1wE_25wanted_symbol_owner_check7SurfaceEB18_
	.section	.rodata._RINvMNtCsjJ35ykBksse_12wanted_round14tile_animationNtB3_8Animator4playNtCshBJVZGvD1wE_25wanted_symbol_owner_check7SurfaceEB18_,"a",@progbits
	.p2align	2, 0x0
.LJTI1_0:
	.word	.LBB1_130
	.word	.LBB1_131
	.word	.LBB1_134
	.word	.LBB1_129

	.literal_position
	.literal .LCPI2_0, _RNvMs2_NtCsjJ35ykBksse_12wanted_round16symbol_animationINtB5_7SymbolsKj300_Kj40_Kj80_Kj10_E4clipCshBJVZGvD1wE_25wanted_symbol_owner_check
	.literal .LCPI2_1, 65932
	.literal .LCPI2_2, 36868
	.literal .LCPI2_3, 36864
	.literal .LCPI2_4, 37192
	.literal .LCPI2_5, 65535
	.literal .LCPI2_6, 37188
	.literal .LCPI2_7, 37190
	.literal .LCPI2_8, 37176
	.literal .LCPI2_9, 21504
	.literal .LCPI2_10, 37184
	.literal .LCPI2_11, 1065646817
	.literal .LCPI2_12, 1202590843
	.literal .LCPI2_13, _RNvMs1_NtCsjJ35ykBksse_12wanted_round16symbol_animationNtB5_4Node6offset
	.literal .LCPI2_14, .Lanon.260888f27f1a08777b466ad23a17c2a5.21
	.literal .LCPI2_15, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI2_16, 65928
	.literal .LCPI2_17, _RNvMs1_NtCsjJ35ykBksse_12wanted_round16symbol_animationNtB5_4Node6offset
	.literal .LCPI2_18, __muldf3
	.literal .LCPI2_19, -1042284544
	.literal .LCPI2_20, __gedf2
	.literal .LCPI2_21, __fixdfsi
	.literal .LCPI2_22, -2147483648
	.literal .LCPI2_23, -4194304
	.literal .LCPI2_24, 1105199103
	.literal .LCPI2_25, __gtdf2
	.literal .LCPI2_26, 2147483647
	.literal .LCPI2_27, __unorddf2
	.literal .LCPI2_28, __floatsidf
	.literal .LCPI2_29, 1063256064
	.literal .LCPI2_30, __muldf3
	.literal .LCPI2_31, __muldf3
	.literal .LCPI2_32, __gedf2
	.literal .LCPI2_33, __fixdfsi
	.literal .LCPI2_34, __gtdf2
	.literal .LCPI2_35, __unorddf2
	.literal .LCPI2_36, __floatsidf
	.literal .LCPI2_37, __muldf3
	.literal .LCPI2_38, _RNvMs1_NtCsjJ35ykBksse_12wanted_round16symbol_animationNtB5_4Node5scale
	.literal .LCPI2_39, 36884
	.literal .LCPI2_40, 36880
	.literal .LCPI2_41, 36936
	.literal .LCPI2_42, 36928
	.literal .LCPI2_43, 36920
	.literal .LCPI2_44, 36916
	.literal .LCPI2_45, 36912
	.literal .LCPI2_46, 36904
	.literal .LCPI2_47, 36896
	.literal .LCPI2_48, 37132
	.literal .LCPI2_49, 37128
	.literal .LCPI2_50, 36940
	.literal .LCPI2_51, 36944
	.literal .LCPI2_52, 36948
	.literal .LCPI2_53, 36952
	.literal .LCPI2_54, 36956
	.literal .LCPI2_55, 36960
	.literal .LCPI2_56, 36964
	.literal .LCPI2_57, 37180
	.literal .LCPI2_58, 37124
	.literal .LCPI2_59, 37120
	.literal .LCPI2_60, 37104
	.literal .LCPI2_61, 37088
	.literal .LCPI2_62, 37072
	.literal .LCPI2_63, 37056
	.literal .LCPI2_64, 37040
	.literal .LCPI2_65, 37024
	.literal .LCPI2_66, 37008
	.literal .LCPI2_67, 36992
	.literal .LCPI2_68, 36988
	.literal .LCPI2_69, 36984
	.literal .LCPI2_70, 36980
	.literal .LCPI2_71, 36972
	.literal .LCPI2_72, _RINvMNtCsjJ35ykBksse_12wanted_round14tile_animationNtB3_8Animator4playNtCshBJVZGvD1wE_25wanted_symbol_owner_check7SurfaceEB18_
	.literal .LCPI2_73, .Lanon.260888f27f1a08777b466ad23a17c2a5.22
	.literal .LCPI2_74, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.section	.rodata._RINvMNtCsjJ35ykBksse_12wanted_round14tile_animationNtB3_8Animator4playNtCshBJVZGvD1wE_25wanted_symbol_owner_check7SurfaceEB18_,"a",@progbits
	.section	.text._RINvMs2_NtCsjJ35ykBksse_12wanted_round16symbol_animationINtB6_7SymbolsKj300_Kj40_Kj80_Kj10_E9play_tileNtCshBJVZGvD1wE_25wanted_symbol_owner_check6LayoutEB1E_,"ax",@progbits
	.p2align	2
	.type	_RINvMs2_NtCsjJ35ykBksse_12wanted_round16symbol_animationINtB6_7SymbolsKj300_Kj40_Kj80_Kj10_E9play_tileNtCshBJVZGvD1wE_25wanted_symbol_owner_check6LayoutEB1E_,@function
_RINvMs2_NtCsjJ35ykBksse_12wanted_round16symbol_animationINtB6_7SymbolsKj300_Kj40_Kj80_Kj10_E9play_tileNtCshBJVZGvD1wE_25wanted_symbol_owner_check6LayoutEB1E_:
	entry	a1, 368
	l32i.n	a8, a7, 12
	bltu	a4, a8, .LBB2_1
	j	.LBB2_10
.LBB2_1:
	s32i	a6, a1, 108
	_slli	a8, a4, 4
	l32i.n	a9, a7, 8
	add.n	a8, a9, a8
	l32i.n	a9, a8, 4
	s32i	a9, a1, 100
	l32i.n	a9, a8, 0
	s32i	a9, a1, 104
	l16ui	a4, a8, 12
	l32i.n	a6, a8, 8
	addi	a10, a1, 112
	l32r	a8, .LCPI2_0
	mov.n	a11, a7
	mov.n	a12, a6
	callx8	a8
	l32i	a9, a1, 172
	l32i	a8, a1, 168
	and	a9, a8, a9
	bnei	a9, -1, .LBB2_2
	j	.LBB2_22
.LBB2_2:
	l32i	a9, a1, 176
	s32i	a9, a1, 312
	l32i	a9, a1, 180
	s32i	a9, a1, 316
	l32i	a9, a1, 184
	s32i	a9, a1, 320
	l32i	a9, a1, 188
	s32i	a9, a1, 324
	l32i	a9, a1, 192
	s32i	a9, a1, 328
	l32i	a9, a1, 196
	s32i	a9, a1, 332
	l32r	a9, .LCPI2_1
	add.n	a11, a2, a9
	l32i.n	a9, a11, 0
	movi.n	a10, 12
	bnei	a9, -1, .LBB2_3
	j	.LBB2_55
.LBB2_3:
	s32i	a11, a1, 64
	s32i	a9, a1, 80
	l32i	a9, a1, 368
	s32i	a9, a1, 92
	l32i	a9, a1, 148
	s32i.n	a9, a1, 52
	l32i	a9, a1, 144
	s32i.n	a9, a1, 48
	l32i	a12, a1, 140
	l32i	a9, a1, 136
	s32i.n	a9, a1, 56
	l32i	a9, a1, 204
	s32i	a9, a1, 88
	l32i	a9, a1, 200
	s32i	a9, a1, 84
	l8ui	a9, a1, 208
	s32i	a9, a1, 68
	l8ui	a9, a1, 209
	s32i.n	a9, a1, 60
	l8ui	a9, a1, 212
	s32i.n	a9, a1, 44
	movi.n	a13, 0
	l32r	a14, .LCPI2_2
	s32i	a6, a1, 76
	s32i	a5, a1, 72
	s32i	a4, a1, 96
	j	.LBB2_5
.LBB2_4:
	movi	a15, 336
	add.n	a13, a13, a15
	l32r	a9, .LCPI2_9
	bne	a13, a9, .LBB2_5
	j	.LBB2_23
.LBB2_5:
	add.n	a15, a2, a13
	add.n	a9, a15, a14
	l32i.n	a9, a9, 0
	l32r	a11, .LCPI2_3
	add.n	a11, a15, a11
	l32i.n	a11, a11, 0
	and	a9, a11, a9
	beqi	a9, -1, .LBB2_4
	l32r	a9, .LCPI2_4
	add.n	a9, a15, a9
	l8ui	a9, a9, 0
	bnei	a9, 1, .LBB2_4
	l32r	a9, .LCPI2_5
	and	a9, a3, a9
	l32r	a11, .LCPI2_6
	add.n	a11, a15, a11
	l16ui	a11, a11, 0
	bne	a11, a9, .LBB2_4
	l32r	a9, .LCPI2_5
	and	a9, a4, a9
	l32r	a11, .LCPI2_7
	add.n	a11, a15, a11
	l16ui	a11, a11, 0
	bne	a11, a9, .LBB2_4
	l32r	a9, .LCPI2_8
	add.n	a9, a15, a9
	l32i.n	a13, a9, 0
	movi.n	a14, 0
	l32r	a15, .LCPI2_2
	l32r	a6, .LCPI2_3
	l32r	a5, .LCPI2_8
	movi	a3, 336
	movi.n	a10, 9
	mov.n	a4, a14
	j	.LBB2_12
.LBB2_10:
	movi.n	a10, 6
	mov.n	a2, a10
	retw.n
.LBB2_11:
	add.n	a14, a14, a3
	addi.n	a4, a4, 1
	l32r	a9, .LCPI2_9
	bne	a14, a9, .LBB2_12
	j	.LBB2_55
.LBB2_12:
	add.n	a12, a2, a14
	add.n	a9, a12, a15
	l32i.n	a9, a9, 0
	add.n	a11, a12, a6
	l32i.n	a11, a11, 0
	and	a9, a11, a9
	beqi	a9, -1, .LBB2_11
	add.n	a9, a12, a5
	l32i.n	a9, a9, 0
	bne	a9, a13, .LBB2_11
	movi.n	a10, 1
	l32i.n	a9, a1, 60
	and	a9, a9, a10
	beqz	a9, .LBB2_16
	l32i	a13, a1, 92
	l32i	a9, a13, 120
	movi.n	a11, -3
	and	a9, a9, a11
	s32i	a9, a13, 120
.LBB2_16:
	l32r	a9, .LCPI2_2
	add.n	a9, a12, a9
	l32i.n	a9, a9, 0
	l32r	a11, .LCPI2_3
	add.n	a11, a12, a11
	l32i.n	a11, a11, 0
	and	a9, a11, a9
	l32i	a13, a1, 76
	l32i	a5, a1, 72
	l32i	a15, a1, 80
	bnei	a9, -1, .LBB2_17
	j	.LBB2_59
.LBB2_17:
	l32r	a9, .LCPI2_10
	add.n	a9, a12, a9
	l32i.n	a9, a9, 0
	addi.n	a9, a9, -1
	bltui	a9, 2, .LBB2_18
	j	.LBB2_56
.LBB2_18:
	movi.n	a11, 48
	mull	a9, a9, a11
	l32i	a11, a1, 92
	add.n	a9, a11, a9
	l32i	a11, a9, 120
	movi.n	a12, 2
	or	a11, a11, a12
	s32i	a11, a9, 120
	l32i	a11, a1, 68
	and	a11, a11, a10
	movi.n	a12, 0
	beqz	a11, .LBB2_57
	mov.n	a6, a13
	l32r	a11, .LCPI2_11
	s32i	a11, a1, 236
	l32r	a11, .LCPI2_12
	s32i	a11, a1, 232
	movi.n	a11, 0
	s32i	a11, a1, 228
	s32i	a11, a1, 224
	s32i	a11, a1, 220
	s32i.n	a11, a1, 60
	s32i	a11, a1, 216
	and	a8, a8, a10
	addi	a10, a9, 80
	beqz	a8, .LBB2_21
	l32i	a8, a1, 332
	s32i	a8, a1, 236
	l32i	a8, a1, 328
	s32i	a8, a1, 232
	l32i	a8, a1, 324
	s32i	a8, a1, 228
	l32i	a8, a1, 320
	s32i	a8, a1, 224
	l32i	a8, a1, 316
	s32i	a8, a1, 220
	l32i	a8, a1, 312
	s32i	a8, a1, 216
.LBB2_21:
	movi	a8, 216
	add.n	a8, a1, a8
	addi	a11, a8, 0
	l32r	a8, .LCPI2_13
	callx8	a8
	l32i.n	a12, a1, 60
	mov.n	a13, a6
	l32i	a15, a1, 80
	j	.LBB2_52
.LBB2_22:
	l8ui	a10, a1, 112
	mov.n	a2, a10
	retw.n
.LBB2_23:
	s32i.n	a12, a1, 40
	movi.n	a13, 0
	l32r	a14, .LCPI2_2
	l32r	a9, .LCPI2_3
	movi.n	a11, 8
	mov.n	a4, a13
.LBB2_24:
	add.n	a6, a2, a13
	add.n	a12, a6, a14
	l32i.n	a12, a12, 0
	add.n	a5, a6, a9
	l32i.n	a5, a5, 0
	and	a12, a5, a12
	beqi	a12, -1, .LBB2_27
	add.n	a13, a13, a15
	addi.n	a4, a4, 1
	l32r	a12, .LCPI2_9
	bne	a13, a12, .LBB2_24
	mov.n	a10, a11
	mov.n	a2, a10
	retw.n
.LBB2_27:
	l32r	a9, .LCPI2_16
	add.n	a11, a2, a9
	l32i.n	a9, a11, 0
	bnei	a9, -1, .LBB2_28
	j	.LBB2_55
.LBB2_28:
	s32i.n	a11, a1, 28
	s32i.n	a9, a1, 36
	movi.n	a10, 1
	l32i	a9, a1, 68
	and	a9, a9, a10
	s32i.n	a10, a1, 32
	beqz	a9, .LBB2_37
	l32i	a12, a1, 92
	l16ui	a9, a12, 176
	bnei	a9, 1, .LBB2_31
	l16ui	a9, a12, 178
	l32r	a10, .LCPI2_5
	l32i	a11, a1, 96
	and	a11, a11, a10
	and	a9, a9, a10
	beq	a9, a11, .LBB2_32
.LBB2_31:
	l32i	a9, a1, 96
	s16i	a9, a12, 178
	movi.n	a9, 1
	s16i	a9, a12, 176
	l32i	a9, a1, 100
	s32i	a9, a12, 76
	l32i	a9, a1, 104
	s32i	a9, a12, 72
.LBB2_32:
	movi.n	a9, 1
	l32i.n	a10, a1, 60
	and	a10, a10, a9
	beqz	a10, .LBB2_34
	l32i	a10, a12, 120
	movi.n	a11, -3
	and	a10, a10, a11
	s32i	a10, a12, 120
.LBB2_34:
	l32i	a10, a12, 168
	movi.n	a11, 2
	s32i	a11, a1, 100
	or	a10, a10, a11
	s32i	a10, a12, 168
	movi.n	a5, 0
	s32i	a5, a1, 244
	s32i	a5, a1, 252
	l32r	a10, .LCPI2_11
	s32i	a10, a1, 260
	l32r	a10, .LCPI2_12
	s32i	a10, a1, 256
	s32i	a5, a1, 248
	s32i	a5, a1, 240
	movi	a10, 128
	add.n	a10, a12, a10
	and	a8, a8, a9
	beqz	a8, .LBB2_36
	l32i	a8, a1, 332
	s32i	a8, a1, 260
	l32i	a8, a1, 328
	s32i	a8, a1, 256
	l32i	a8, a1, 324
	s32i	a8, a1, 252
	l32i	a8, a1, 320
	s32i	a8, a1, 248
	l32i	a8, a1, 316
	s32i	a8, a1, 244
	l32i	a8, a1, 312
	s32i	a8, a1, 240
.LBB2_36:
	movi	a8, 240
	add.n	a8, a1, a8
	addi	a11, a8, 0
	l32r	a8, .LCPI2_17
	callx8	a8
	s32i.n	a5, a1, 60
	s32i.n	a5, a1, 44
	j	.LBB2_38
.LBB2_37:
	l32i	a5, a1, 92
	l32i	a8, a5, 92
	s32i	a8, a1, 276
	l32i	a8, a5, 88
	s32i	a8, a1, 272
	l32i	a8, a5, 84
	s32i	a8, a1, 268
	l32i	a8, a5, 80
	s32i	a8, a1, 264
	l32i.n	a8, a1, 44
	and	a9, a8, a10
	movi.n	a8, 0
	s32i	a10, a1, 100
	s32i.n	a10, a1, 60
	s32i.n	a8, a1, 44
	beqz	a9, .LBB2_51
.LBB2_38:
	l32r	a8, .LCPI2_18
	l32i.n	a10, a1, 48
	l32i.n	a11, a1, 52
	l32i	a12, a1, 84
	l32i	a13, a1, 88
	callx8	a8
	mov.n	a5, a10
	s32i	a11, a1, 68
	movi.n	a12, 0
	s32i	a12, a1, 104
	l32r	a13, .LCPI2_19
	l32r	a8, .LCPI2_20
	s32i.n	a13, a1, 48
	callx8	a8
	s32i.n	a10, a1, 24
	l32r	a8, .LCPI2_21
	s32i.n	a5, a1, 16
	mov.n	a10, a5
	l32i	a11, a1, 68
	callx8	a8
	l32r	a8, .LCPI2_22
	s32i.n	a8, a1, 52
	l32i	a9, a1, 104
	l32i.n	a11, a1, 24
	blt	a11, a9, .LBB2_40
	mov.n	a8, a10
.LBB2_40:
	s32i.n	a8, a1, 12
	l32r	a12, .LCPI2_23
	l32r	a13, .LCPI2_24
	l32r	a8, .LCPI2_25
	l32i.n	a5, a1, 16
	mov.n	a10, a5
	l32i	a11, a1, 68
	s32i.n	a12, a1, 24
	s32i.n	a13, a1, 20
	callx8	a8
	l32r	a9, .LCPI2_26
	l32i	a8, a1, 104
	bge	a8, a10, .LBB2_42
	s32i.n	a9, a1, 12
.LBB2_42:
	s32i.n	a9, a1, 8
	l32r	a8, .LCPI2_27
	mov.n	a10, a5
	l32i	a11, a1, 68
	mov.n	a12, a5
	mov.n	a13, a11
	callx8	a8
	mov.n	a8, a10
	l32i	a9, a1, 104
	mov.n	a10, a9
	bne	a8, a9, .LBB2_44
	l32i.n	a10, a1, 12
.LBB2_44:
	l32r	a8, .LCPI2_28
	callx8	a8
	l32r	a13, .LCPI2_29
	l32r	a8, .LCPI2_30
	l32i	a12, a1, 104
	s32i	a13, a1, 68
	callx8	a8
	s32i	a11, a1, 124
	s32i	a10, a1, 120
	l32r	a8, .LCPI2_31
	l32i.n	a10, a1, 56
	l32i.n	a11, a1, 40
	l32i	a12, a1, 84
	l32i	a13, a1, 88
	callx8	a8
	mov.n	a5, a10
	s32i.n	a11, a1, 56
	l32r	a8, .LCPI2_32
	l32i	a12, a1, 104
	l32i.n	a13, a1, 48
	callx8	a8
	s32i	a10, a1, 84
	l32r	a8, .LCPI2_33
	s32i	a5, a1, 88
	mov.n	a10, a5
	l32i.n	a5, a1, 56
	mov.n	a11, a5
	callx8	a8
	l32i	a8, a1, 104
	l32i	a9, a1, 84
	blt	a9, a8, .LBB2_46
	s32i.n	a10, a1, 52
.LBB2_46:
	l32r	a8, .LCPI2_34
	l32i	a10, a1, 88
	mov.n	a11, a5
	l32i.n	a12, a1, 24
	l32i.n	a13, a1, 20
	callx8	a8
	l32i	a8, a1, 104
	bge	a8, a10, .LBB2_48
	l32i.n	a8, a1, 8
	s32i.n	a8, a1, 52
.LBB2_48:
	l32r	a8, .LCPI2_35
	l32i	a10, a1, 88
	mov.n	a11, a5
	mov.n	a12, a10
	mov.n	a13, a5
	callx8	a8
	mov.n	a8, a10
	l32i	a9, a1, 104
	mov.n	a10, a9
	bne	a8, a9, .LBB2_50
	l32i.n	a10, a1, 52
.LBB2_50:
	l32r	a8, .LCPI2_36
	callx8	a8
	l32r	a8, .LCPI2_37
	l32i	a12, a1, 104
	l32i	a13, a1, 68
	callx8	a8
	s32i	a11, a1, 116
	s32i	a10, a1, 112
	movi.n	a8, 48
	l32i	a9, a1, 100
	mull	a8, a9, a8
	l32i	a5, a1, 92
	add.n	a8, a5, a8
	addi	a10, a8, 32
	addi	a11, a1, 112
	l32r	a8, .LCPI2_38
	callx8	a8
	l32i	a8, a1, 100
	addi.n	a8, a8, -1
.LBB2_51:
	movi.n	a9, 40
	mull	a8, a8, a9
	add.n	a8, a5, a8
	l32i.n	a10, a8, 32
	l32i.n	a11, a8, 36
	movi.n	a8, 0
	s32i	a8, a1, 308
	s32i	a8, a1, 304
	s32i	a8, a1, 300
	s32i	a8, a1, 296
	s32i	a8, a1, 292
	s32i	a8, a1, 288
	l32i.n	a9, a1, 36
	addi.n	a9, a9, 1
	l32i.n	a12, a1, 28
	s32i.n	a9, a12, 0
	l32r	a9, .LCPI2_39
	add.n	a9, a6, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI2_2
	add.n	a9, a6, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI2_40
	add.n	a9, a6, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI2_3
	add.n	a9, a6, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI2_41
	add.n	a12, a6, a9
	movi.n	a9, -1
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI2_42
	add.n	a12, a6, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI2_43
	add.n	a12, a6, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI2_44
	add.n	a12, a6, a12
	s32i.n	a11, a12, 0
	l32r	a11, .LCPI2_45
	add.n	a11, a6, a11
	s32i.n	a10, a11, 0
	l32r	a10, .LCPI2_46
	add.n	a10, a6, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI2_47
	add.n	a10, a6, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI2_48
	add.n	a11, a6, a10
	l32i	a10, a1, 308
	s32i	a10, a1, 104
	l32i	a12, a1, 304
	l32i	a13, a1, 300
	l32i	a14, a1, 296
	l32i	a15, a1, 292
	l32i	a5, a1, 288
	l32i	a10, a1, 284
	s32i.n	a9, a11, 0
	l32r	a11, .LCPI2_49
	add.n	a11, a6, a11
	s32i.n	a9, a11, 0
	l32r	a11, .LCPI2_50
	add.n	a11, a6, a11
	s32i.n	a10, a11, 0
	l32r	a10, .LCPI2_51
	add.n	a10, a6, a10
	s32i.n	a5, a10, 0
	l32r	a10, .LCPI2_52
	add.n	a10, a6, a10
	s32i.n	a15, a10, 0
	l32r	a10, .LCPI2_53
	add.n	a10, a6, a10
	s32i.n	a14, a10, 0
	l32r	a10, .LCPI2_54
	add.n	a10, a6, a10
	s32i.n	a13, a10, 0
	l32r	a10, .LCPI2_55
	add.n	a10, a6, a10
	s32i.n	a12, a10, 0
	l32r	a10, .LCPI2_56
	add.n	a10, a6, a10
	l32i	a11, a1, 104
	s32i.n	a11, a10, 0
	l32r	a10, .LCPI2_4
	add.n	a10, a6, a10
	l32i.n	a12, a1, 32
	s8i	a12, a10, 0
	l32r	a10, .LCPI2_7
	add.n	a10, a6, a10
	l32i	a11, a1, 96
	s16i	a11, a10, 0
	l32r	a10, .LCPI2_6
	add.n	a10, a6, a10
	s16i	a3, a10, 0
	l32r	a10, .LCPI2_10
	add.n	a10, a6, a10
	l32i	a11, a1, 100
	s32i.n	a11, a10, 0
	l32r	a10, .LCPI2_57
	add.n	a10, a6, a10
	l32i	a13, a1, 76
	s32i.n	a13, a10, 0
	l32r	a10, .LCPI2_8
	add.n	a10, a6, a10
	l32i.n	a11, a1, 36
	s32i.n	a11, a10, 0
	l32r	a10, .LCPI2_58
	add.n	a10, a6, a10
	s32i.n	a12, a10, 0
	l32r	a10, .LCPI2_59
	add.n	a10, a6, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI2_60
	add.n	a10, a6, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI2_61
	add.n	a10, a6, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI2_62
	add.n	a10, a6, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI2_63
	add.n	a10, a6, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI2_64
	add.n	a10, a6, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI2_65
	add.n	a10, a6, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI2_66
	add.n	a10, a6, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI2_67
	add.n	a10, a6, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI2_68
	add.n	a10, a6, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI2_69
	add.n	a10, a6, a10
	s32i.n	a8, a10, 0
	l32r	a8, .LCPI2_70
	add.n	a8, a6, a8
	s32i.n	a9, a8, 0
	l32r	a8, .LCPI2_71
	add.n	a8, a6, a8
	s32i.n	a9, a8, 0
	l32i	a5, a1, 72
	l32i	a15, a1, 80
	l32i.n	a12, a1, 44
.LBB2_52:
	movi	a8, 336
	mull	a8, a4, a8
	add.n	a8, a2, a8
	l32r	a9, .LCPI2_2
	add.n	a9, a8, a9
	l32i.n	a9, a9, 0
	l32r	a10, .LCPI2_3
	add.n	a10, a8, a10
	l32i.n	a8, a10, 0
	and	a8, a8, a9
	beqi	a8, -1, .LBB2_58
	addi.n	a8, a15, 1
	l32i	a9, a1, 64
	s32i.n	a8, a9, 0
	l32i.n	a8, a1, 60
	s32i	a8, a10, 264
	s32i	a12, a10, 268
	l32i	a8, a1, 264
	s32i	a8, a10, 272
	l32i	a8, a1, 268
	s32i	a8, a10, 276
	l32i	a8, a1, 272
	s32i	a8, a10, 280
	l32i	a8, a1, 276
	s32i	a8, a10, 284
	l32i	a8, a1, 96
	s16i	a8, a10, 308
	movi.n	a8, 1
	s32i	a8, a10, 304
	s32i	a13, a10, 300
	s32i	a15, a10, 296
	l32i	a8, a1, 108
	s32i	a8, a10, 292
	s32i	a5, a10, 288
	l32i	a8, a10, 320
	addi.n	a8, a8, -1
	bgeui	a8, 2, .LBB2_56
	movi.n	a9, 40
	mull	a8, a8, a9
	l32i	a9, a1, 92
	add.n	a8, a9, a8
	l32i.n	a11, a7, 16
	l32i.n	a12, a7, 20
	s32i.n	a8, a1, 0
	movi.n	a14, 0
	l32r	a8, .LCPI2_72
	callx8	a8
.LBB2_55:
	mov.n	a2, a10
	retw.n
.LBB2_56:
	movi.n	a10, 10
	mov.n	a2, a10
	retw.n
.LBB2_57:
	s32i.n	a12, a1, 60
	j	.LBB2_52
.LBB2_58:
	l32r	a10, .LCPI2_73
	l32r	a8, .LCPI2_74
	callx8	a8
.LBB2_59:
	l32r	a10, .LCPI2_14
	l32r	a8, .LCPI2_15
	callx8	a8
.Lfunc_end2:
	.size	_RINvMs2_NtCsjJ35ykBksse_12wanted_round16symbol_animationINtB6_7SymbolsKj300_Kj40_Kj80_Kj10_E9play_tileNtCshBJVZGvD1wE_25wanted_symbol_owner_check6LayoutEB1E_, .Lfunc_end2-_RINvMs2_NtCsjJ35ykBksse_12wanted_round16symbol_animationINtB6_7SymbolsKj300_Kj40_Kj80_Kj10_E9play_tileNtCshBJVZGvD1wE_25wanted_symbol_owner_check6LayoutEB1E_

	.literal_position
	.literal .LCPI3_0, 1431655765
	.literal .LCPI3_1, 858993459
	.literal .LCPI3_2, 252645135
	.literal .LCPI3_3, 16843009
	.literal .LCPI3_4, _RINvNtNtNtNtCsl0oeNk2RCTH_4core5slice4sort8unstable9quicksort9quicksortNtNtCsjJ35ykBksse_12wanted_round16symbol_animation6HandleNCINvMB8_SB17_20sort_unstable_by_keymNCNvMs2_B19_INtB19_7SymbolsKj300_Kj40_Kj80_Kj10_E6mappeds_0E0ECshBJVZGvD1wE_25wanted_symbol_owner_check
	.section	.text._RINvMs2_NtCsjJ35ykBksse_12wanted_round16symbol_animationINtB6_7SymbolsKj300_Kj40_Kj80_Kj10_E9play_tileNtCshBJVZGvD1wE_25wanted_symbol_owner_check6LayoutEB1E_,"ax",@progbits
	.section	.text._RINvNtNtNtCsl0oeNk2RCTH_4core5slice4sort8unstable7ipnsortNtNtCsjJ35ykBksse_12wanted_round16symbol_animation6HandleNCINvMB6_SBT_20sort_unstable_by_keymNCNvMs2_BV_INtBV_7SymbolsKj300_Kj40_Kj80_Kj10_E6mappeds_0E0ECshBJVZGvD1wE_25wanted_symbol_owner_check,"ax",@progbits
	.global	_RINvNtNtNtCsl0oeNk2RCTH_4core5slice4sort8unstable7ipnsortNtNtCsjJ35ykBksse_12wanted_round16symbol_animation6HandleNCINvMB6_SBT_20sort_unstable_by_keymNCNvMs2_BV_INtBV_7SymbolsKj300_Kj40_Kj80_Kj10_E6mappeds_0E0ECshBJVZGvD1wE_25wanted_symbol_owner_check
	.p2align	2
	.type	_RINvNtNtNtCsl0oeNk2RCTH_4core5slice4sort8unstable7ipnsortNtNtCsjJ35ykBksse_12wanted_round16symbol_animation6HandleNCINvMB6_SBT_20sort_unstable_by_keymNCNvMs2_BV_INtBV_7SymbolsKj300_Kj40_Kj80_Kj10_E6mappeds_0E0ECshBJVZGvD1wE_25wanted_symbol_owner_check,@function
_RINvNtNtNtCsl0oeNk2RCTH_4core5slice4sort8unstable7ipnsortNtNtCsjJ35ykBksse_12wanted_round16symbol_animation6HandleNCINvMB6_SBT_20sort_unstable_by_keymNCNvMs2_BV_INtBV_7SymbolsKj300_Kj40_Kj80_Kj10_E6mappeds_0E0ECshBJVZGvD1wE_25wanted_symbol_owner_check:
	entry	a1, 32
	bgeui	a3, 2, .LBB3_1
	j	.LBB3_16
.LBB3_1:
	l32i.n	a8, a2, 0
	l32i.n	a9, a2, 4
	bgeu	a9, a8, .LBB3_6
	beqi	a3, 2, .LBB3_7
	addi.n	a11, a2, 8
	movi.n	a10, 2
	mov.n	a12, a9
.LBB3_4:
	l32i.n	a13, a11, 0
	bgeu	a13, a12, .LBB3_8
	addi.n	a11, a11, 4
	addi.n	a10, a10, 1
	mov.n	a12, a13
	bne	a3, a10, .LBB3_4
	j	.LBB3_13
.LBB3_6:
	bnei	a3, 2, .LBB3_10
.LBB3_7:
	movi.n	a10, 2
.LBB3_8:
	bne	a10, a3, .LBB3_9
	j	.LBB3_13
.LBB3_9:
	srli	a8, a3, 1
	or	a8, a3, a8
	srli	a9, a8, 2
	or	a8, a8, a9
	srli	a9, a8, 4
	or	a8, a8, a9
	srli	a9, a8, 8
	or	a8, a8, a9
	extui	a9, a8, 16, 16
	or	a8, a8, a9
	movi.n	a9, -1
	xor	a8, a8, a9
	movi.n	a9, -2
	and	a9, a8, a9
	srli	a8, a8, 1
	l32r	a10, .LCPI3_0
	and	a8, a8, a10
	sub	a8, a9, a8
	l32r	a9, .LCPI3_1
	and	a10, a8, a9
	srli	a8, a8, 2
	and	a8, a8, a9
	add.n	a8, a10, a8
	srli	a9, a8, 4
	add.n	a8, a8, a9
	l32r	a9, .LCPI3_2
	and	a8, a8, a9
	l32r	a9, .LCPI3_3
	mull	a8, a8, a9
	extui	a8, a8, 23, 9
	movi	a9, 510
	and	a8, a8, a9
	movi.n	a9, 62
	xor	a13, a8, a9
	movi.n	a12, 0
	l32r	a8, .LCPI3_4
	mov.n	a10, a2
	mov.n	a11, a3
	mov.n	a14, a4
	callx8	a8
	retw.n
.LBB3_10:
	addi.n	a11, a2, 8
	movi.n	a10, 2
	mov.n	a12, a9
.LBB3_11:
	l32i.n	a13, a11, 0
	bgeu	a13, a12, .LBB3_12
	j	.LBB3_8
.LBB3_12:
	addi.n	a11, a11, 4
	addi.n	a10, a10, 1
	mov.n	a12, a13
	bne	a3, a10, .LBB3_11
.LBB3_13:
	bgeu	a9, a8, .LBB3_16
	addx4	a8, a3, a2
	addi	a8, a8, -4
	srli	a9, a3, 1
.LBB3_15:
	l32i.n	a10, a2, 0
	l32i.n	a11, a8, 0
	s32i.n	a11, a2, 0
	s32i.n	a10, a8, 0
	addi	a8, a8, -4
	addi.n	a2, a2, 4
	addi.n	a9, a9, -1
	bnez	a9, .LBB3_15
.LBB3_16:
	retw.n
.Lfunc_end3:
	.size	_RINvNtNtNtCsl0oeNk2RCTH_4core5slice4sort8unstable7ipnsortNtNtCsjJ35ykBksse_12wanted_round16symbol_animation6HandleNCINvMB6_SBT_20sort_unstable_by_keymNCNvMs2_BV_INtBV_7SymbolsKj300_Kj40_Kj80_Kj10_E6mappeds_0E0ECshBJVZGvD1wE_25wanted_symbol_owner_check, .Lfunc_end3-_RINvNtNtNtCsl0oeNk2RCTH_4core5slice4sort8unstable7ipnsortNtNtCsjJ35ykBksse_12wanted_round16symbol_animation6HandleNCINvMB6_SBT_20sort_unstable_by_keymNCNvMs2_BV_INtBV_7SymbolsKj300_Kj40_Kj80_Kj10_E6mappeds_0E0ECshBJVZGvD1wE_25wanted_symbol_owner_check

	.literal_position
	.literal .LCPI4_0, _RINvNtNtNtNtCsl0oeNk2RCTH_4core5slice4sort6shared5pivot11median3_recNtNtCsjJ35ykBksse_12wanted_round16symbol_animation6HandleNCINvMB8_SB14_20sort_unstable_by_keymNCNvMs2_B16_INtB16_7SymbolsKj300_Kj40_Kj80_Kj10_E6mappeds_0E0ECshBJVZGvD1wE_25wanted_symbol_owner_check
	.literal .LCPI4_1, _RINvNtNtNtNtCsl0oeNk2RCTH_4core5slice4sort6shared5pivot11median3_recNtNtCsjJ35ykBksse_12wanted_round16symbol_animation6HandleNCINvMB8_SB14_20sort_unstable_by_keymNCNvMs2_B16_INtB16_7SymbolsKj300_Kj40_Kj80_Kj10_E6mappeds_0E0ECshBJVZGvD1wE_25wanted_symbol_owner_check
	.literal .LCPI4_2, _RINvNtNtNtNtCsl0oeNk2RCTH_4core5slice4sort6shared5pivot11median3_recNtNtCsjJ35ykBksse_12wanted_round16symbol_animation6HandleNCINvMB8_SB14_20sort_unstable_by_keymNCNvMs2_B16_INtB16_7SymbolsKj300_Kj40_Kj80_Kj10_E6mappeds_0E0ECshBJVZGvD1wE_25wanted_symbol_owner_check
	.section	.text._RINvNtNtNtCsl0oeNk2RCTH_4core5slice4sort8unstable7ipnsortNtNtCsjJ35ykBksse_12wanted_round16symbol_animation6HandleNCINvMB6_SBT_20sort_unstable_by_keymNCNvMs2_BV_INtBV_7SymbolsKj300_Kj40_Kj80_Kj10_E6mappeds_0E0ECshBJVZGvD1wE_25wanted_symbol_owner_check,"ax",@progbits
	.section	.text._RINvNtNtNtNtCsl0oeNk2RCTH_4core5slice4sort6shared5pivot11median3_recNtNtCsjJ35ykBksse_12wanted_round16symbol_animation6HandleNCINvMB8_SB14_20sort_unstable_by_keymNCNvMs2_B16_INtB16_7SymbolsKj300_Kj40_Kj80_Kj10_E6mappeds_0E0ECshBJVZGvD1wE_25wanted_symbol_owner_check,"ax",@progbits
	.p2align	2
	.type	_RINvNtNtNtNtCsl0oeNk2RCTH_4core5slice4sort6shared5pivot11median3_recNtNtCsjJ35ykBksse_12wanted_round16symbol_animation6HandleNCINvMB8_SB14_20sort_unstable_by_keymNCNvMs2_B16_INtB16_7SymbolsKj300_Kj40_Kj80_Kj10_E6mappeds_0E0ECshBJVZGvD1wE_25wanted_symbol_owner_check,@function
_RINvNtNtNtNtCsl0oeNk2RCTH_4core5slice4sort6shared5pivot11median3_recNtNtCsjJ35ykBksse_12wanted_round16symbol_animation6HandleNCINvMB8_SB14_20sort_unstable_by_keymNCNvMs2_B16_INtB16_7SymbolsKj300_Kj40_Kj80_Kj10_E6mappeds_0E0ECshBJVZGvD1wE_25wanted_symbol_owner_check:
	entry	a1, 32
	bltui	a5, 8, .LBB4_2
	srli	a7, a5, 3
	_slli	a6, a7, 4
	add.n	a11, a2, a6
	movi.n	a8, 28
	mull	a5, a7, a8
	add.n	a12, a2, a5
	l32r	a8, .LCPI4_0
	mov.n	a10, a2
	mov.n	a13, a7
	callx8	a8
	mov.n	a2, a10
	add.n	a11, a3, a6
	add.n	a12, a3, a5
	l32r	a8, .LCPI4_1
	mov.n	a10, a3
	mov.n	a13, a7
	callx8	a8
	mov.n	a3, a10
	add.n	a11, a4, a6
	add.n	a12, a4, a5
	l32r	a8, .LCPI4_2
	mov.n	a10, a4
	mov.n	a13, a7
	callx8	a8
	mov.n	a4, a10
.LBB4_2:
	l32i.n	a10, a4, 0
	l32i.n	a14, a3, 0
	movi.n	a8, 0
	movi.n	a9, 1
	mov.n	a13, a9
	bgeu	a14, a10, .LBB4_8
	l32i.n	a12, a2, 0
	mov.n	a11, a9
	bgeu	a12, a14, .LBB4_9
.LBB4_4:
	xor	a13, a11, a13
	beq	a13, a8, .LBB4_10
.LBB4_5:
	bgeu	a12, a10, .LBB4_11
.LBB4_6:
	xor	a9, a11, a9
	beq	a9, a8, .LBB4_12
.LBB4_7:
	retw.n
.LBB4_8:
	mov.n	a13, a8
	l32i.n	a12, a2, 0
	mov.n	a11, a9
	bltu	a12, a14, .LBB4_4
.LBB4_9:
	mov.n	a11, a8
	xor	a13, a11, a13
	bne	a13, a8, .LBB4_5
.LBB4_10:
	mov.n	a4, a3
	bltu	a12, a10, .LBB4_6
.LBB4_11:
	mov.n	a9, a8
	xor	a9, a11, a9
	bne	a9, a8, .LBB4_7
.LBB4_12:
	mov.n	a2, a4
	retw.n
.Lfunc_end4:
	.size	_RINvNtNtNtNtCsl0oeNk2RCTH_4core5slice4sort6shared5pivot11median3_recNtNtCsjJ35ykBksse_12wanted_round16symbol_animation6HandleNCINvMB8_SB14_20sort_unstable_by_keymNCNvMs2_B16_INtB16_7SymbolsKj300_Kj40_Kj80_Kj10_E6mappeds_0E0ECshBJVZGvD1wE_25wanted_symbol_owner_check, .Lfunc_end4-_RINvNtNtNtNtCsl0oeNk2RCTH_4core5slice4sort6shared5pivot11median3_recNtNtCsjJ35ykBksse_12wanted_round16symbol_animation6HandleNCINvMB8_SB14_20sort_unstable_by_keymNCNvMs2_B16_INtB16_7SymbolsKj300_Kj40_Kj80_Kj10_E6mappeds_0E0ECshBJVZGvD1wE_25wanted_symbol_owner_check

	.section	.text._RINvNtNtNtNtCsl0oeNk2RCTH_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtNtCsjJ35ykBksse_12wanted_round16symbol_animation6HandleNCINvMB8_SB1m_20sort_unstable_by_keymNCNvMs2_B1o_INtB1o_7SymbolsKj300_Kj40_Kj80_Kj10_E6mappeds_0E0ECshBJVZGvD1wE_25wanted_symbol_owner_check,"ax",@progbits
	.p2align	2
	.type	_RINvNtNtNtNtCsl0oeNk2RCTH_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtNtCsjJ35ykBksse_12wanted_round16symbol_animation6HandleNCINvMB8_SB1m_20sort_unstable_by_keymNCNvMs2_B1o_INtB1o_7SymbolsKj300_Kj40_Kj80_Kj10_E6mappeds_0E0ECshBJVZGvD1wE_25wanted_symbol_owner_check,@function
_RINvNtNtNtNtCsl0oeNk2RCTH_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtNtCsjJ35ykBksse_12wanted_round16symbol_animation6HandleNCINvMB8_SB1m_20sort_unstable_by_keymNCNvMs2_B1o_INtB1o_7SymbolsKj300_Kj40_Kj80_Kj10_E6mappeds_0E0ECshBJVZGvD1wE_25wanted_symbol_owner_check:
	entry	a1, 32
	bltu	a3, a4, .LBB5_12
	bne	a4, a3, .LBB5_3
.LBB5_2:
	retw.n
.LBB5_3:
	addx4	a8, a3, a2
	addx4	a9, a4, a2
	_slli	a10, a4, 2
	j	.LBB5_7
.LBB5_4:
	mov.n	a12, a2
.LBB5_5:
	s32i.n	a11, a12, 0
.LBB5_6:
	addi.n	a10, a10, 4
	addi.n	a9, a9, 4
	beq	a9, a8, .LBB5_2
.LBB5_7:
	l32i.n	a11, a9, 0
	addi	a12, a9, -4
	l32i.n	a13, a12, 0
	bgeu	a11, a13, .LBB5_6
	mov.n	a12, a10
.LBB5_9:
	add.n	a14, a2, a12
	s32i.n	a13, a14, 0
	beqi	a12, 4, .LBB5_4
	addi	a13, a14, -8
	l32i.n	a13, a13, 0
	addi	a12, a12, -4
	bltu	a11, a13, .LBB5_9
	add.n	a12, a2, a12
	j	.LBB5_5
.LBB5_12:
	ill.n
.Lfunc_end5:
	.size	_RINvNtNtNtNtCsl0oeNk2RCTH_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtNtCsjJ35ykBksse_12wanted_round16symbol_animation6HandleNCINvMB8_SB1m_20sort_unstable_by_keymNCNvMs2_B1o_INtB1o_7SymbolsKj300_Kj40_Kj80_Kj10_E6mappeds_0E0ECshBJVZGvD1wE_25wanted_symbol_owner_check, .Lfunc_end5-_RINvNtNtNtNtCsl0oeNk2RCTH_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtNtCsjJ35ykBksse_12wanted_round16symbol_animation6HandleNCINvMB8_SB1m_20sort_unstable_by_keymNCNvMs2_B1o_INtB1o_7SymbolsKj300_Kj40_Kj80_Kj10_E6mappeds_0E0ECshBJVZGvD1wE_25wanted_symbol_owner_check

	.section	.text._RINvNtNtNtNtCsl0oeNk2RCTH_4core5slice4sort8unstable8heapsort8heapsortNtNtCsjJ35ykBksse_12wanted_round16symbol_animation6HandleNCINvMB8_SB15_20sort_unstable_by_keymNCNvMs2_B17_INtB17_7SymbolsKj300_Kj40_Kj80_Kj10_E6mappeds_0E0ECshBJVZGvD1wE_25wanted_symbol_owner_check,"ax",@progbits
	.global	_RINvNtNtNtNtCsl0oeNk2RCTH_4core5slice4sort8unstable8heapsort8heapsortNtNtCsjJ35ykBksse_12wanted_round16symbol_animation6HandleNCINvMB8_SB15_20sort_unstable_by_keymNCNvMs2_B17_INtB17_7SymbolsKj300_Kj40_Kj80_Kj10_E6mappeds_0E0ECshBJVZGvD1wE_25wanted_symbol_owner_check
	.p2align	2
	.type	_RINvNtNtNtNtCsl0oeNk2RCTH_4core5slice4sort8unstable8heapsort8heapsortNtNtCsjJ35ykBksse_12wanted_round16symbol_animation6HandleNCINvMB8_SB15_20sort_unstable_by_keymNCNvMs2_B17_INtB17_7SymbolsKj300_Kj40_Kj80_Kj10_E6mappeds_0E0ECshBJVZGvD1wE_25wanted_symbol_owner_check,@function
_RINvNtNtNtNtCsl0oeNk2RCTH_4core5slice4sort8unstable8heapsort8heapsortNtNtCsjJ35ykBksse_12wanted_round16symbol_animation6HandleNCINvMB8_SB15_20sort_unstable_by_keymNCNvMs2_B17_INtB17_7SymbolsKj300_Kj40_Kj80_Kj10_E6mappeds_0E0ECshBJVZGvD1wE_25wanted_symbol_owner_check:
	entry	a1, 32
	srli	a8, a3, 1
	add.n	a8, a8, a3
	beqz	a8, .LBB6_13
	movi.n	a9, 0
	movi.n	a10, 1
	j	.LBB6_3
.LBB6_2:
	beqz	a8, .LBB6_13
.LBB6_3:
	addi.n	a8, a8, -1
	bgeu	a8, a3, .LBB6_5
	addx4	a11, a8, a2
	l32i.n	a12, a11, 0
	l32i.n	a13, a2, 0
	s32i.n	a12, a2, 0
	s32i.n	a13, a11, 0
	mov.n	a12, a9
	minu	a11, a3, a8
	_slli	a14, a12, 1
	or	a13, a14, a10
	bltu	a13, a11, .LBB6_6
	j	.LBB6_2
.LBB6_5:
	sub	a12, a8, a3
	minu	a11, a3, a8
	_slli	a14, a12, 1
	or	a13, a14, a10
	bgeu	a13, a11, .LBB6_2
.LBB6_6:
	addi.n	a14, a14, 2
	bgeu	a14, a11, .LBB6_10
	addx4	a14, a14, a2
	l32i.n	a15, a14, 0
	addx4	a14, a13, a2
	l32i.n	a7, a14, 0
	mov.n	a14, a10
	bltu	a7, a15, .LBB6_9
	mov.n	a14, a9
.LBB6_9:
	add.n	a15, a13, a14
	j	.LBB6_11
.LBB6_10:
	mov.n	a15, a13
.LBB6_11:
	addx4	a13, a15, a2
	l32i.n	a14, a13, 0
	addx4	a12, a12, a2
	l32i.n	a7, a12, 0
	bgeu	a7, a14, .LBB6_2
	s32i.n	a14, a12, 0
	s32i.n	a7, a13, 0
	_slli	a14, a15, 1
	movi.n	a12, 1
	or	a13, a14, a12
	mov.n	a12, a15
	bltu	a13, a11, .LBB6_6
	j	.LBB6_2
.LBB6_13:
	retw.n
.Lfunc_end6:
	.size	_RINvNtNtNtNtCsl0oeNk2RCTH_4core5slice4sort8unstable8heapsort8heapsortNtNtCsjJ35ykBksse_12wanted_round16symbol_animation6HandleNCINvMB8_SB15_20sort_unstable_by_keymNCNvMs2_B17_INtB17_7SymbolsKj300_Kj40_Kj80_Kj10_E6mappeds_0E0ECshBJVZGvD1wE_25wanted_symbol_owner_check, .Lfunc_end6-_RINvNtNtNtNtCsl0oeNk2RCTH_4core5slice4sort8unstable8heapsort8heapsortNtNtCsjJ35ykBksse_12wanted_round16symbol_animation6HandleNCINvMB8_SB15_20sort_unstable_by_keymNCNvMs2_B17_INtB17_7SymbolsKj300_Kj40_Kj80_Kj10_E6mappeds_0E0ECshBJVZGvD1wE_25wanted_symbol_owner_check

	.literal_position
	.literal .LCPI7_0, _RINvNtNtNtNtCsl0oeNk2RCTH_4core5slice4sort6shared5pivot11median3_recNtNtCsjJ35ykBksse_12wanted_round16symbol_animation6HandleNCINvMB8_SB14_20sort_unstable_by_keymNCNvMs2_B16_INtB16_7SymbolsKj300_Kj40_Kj80_Kj10_E6mappeds_0E0ECshBJVZGvD1wE_25wanted_symbol_owner_check
	.literal .LCPI7_1, _RINvNtNtNtNtCsl0oeNk2RCTH_4core5slice4sort8unstable9quicksort9quicksortNtNtCsjJ35ykBksse_12wanted_round16symbol_animation6HandleNCINvMB8_SB17_20sort_unstable_by_keymNCNvMs2_B19_INtB19_7SymbolsKj300_Kj40_Kj80_Kj10_E6mappeds_0E0ECshBJVZGvD1wE_25wanted_symbol_owner_check
	.literal .LCPI7_2, _RINvNtNtNtNtCsl0oeNk2RCTH_4core5slice4sort8unstable8heapsort8heapsortNtNtCsjJ35ykBksse_12wanted_round16symbol_animation6HandleNCINvMB8_SB15_20sort_unstable_by_keymNCNvMs2_B17_INtB17_7SymbolsKj300_Kj40_Kj80_Kj10_E6mappeds_0E0ECshBJVZGvD1wE_25wanted_symbol_owner_check
	.literal .LCPI7_3, memcpy
	.literal .LCPI7_4, _RNvNtNtNtNtCsl0oeNk2RCTH_4core5slice4sort6shared9smallsort22panic_on_ord_violation
	.section	.text._RINvNtNtNtNtCsl0oeNk2RCTH_4core5slice4sort8unstable8heapsort8heapsortNtNtCsjJ35ykBksse_12wanted_round16symbol_animation6HandleNCINvMB8_SB15_20sort_unstable_by_keymNCNvMs2_B17_INtB17_7SymbolsKj300_Kj40_Kj80_Kj10_E6mappeds_0E0ECshBJVZGvD1wE_25wanted_symbol_owner_check,"ax",@progbits
	.section	.text._RINvNtNtNtNtCsl0oeNk2RCTH_4core5slice4sort8unstable9quicksort9quicksortNtNtCsjJ35ykBksse_12wanted_round16symbol_animation6HandleNCINvMB8_SB17_20sort_unstable_by_keymNCNvMs2_B19_INtB19_7SymbolsKj300_Kj40_Kj80_Kj10_E6mappeds_0E0ECshBJVZGvD1wE_25wanted_symbol_owner_check,"ax",@progbits
	.p2align	2
	.type	_RINvNtNtNtNtCsl0oeNk2RCTH_4core5slice4sort8unstable9quicksort9quicksortNtNtCsjJ35ykBksse_12wanted_round16symbol_animation6HandleNCINvMB8_SB17_20sort_unstable_by_keymNCNvMs2_B19_INtB19_7SymbolsKj300_Kj40_Kj80_Kj10_E6mappeds_0E0ECshBJVZGvD1wE_25wanted_symbol_owner_check,@function
_RINvNtNtNtNtCsl0oeNk2RCTH_4core5slice4sort8unstable9quicksort9quicksortNtNtCsjJ35ykBksse_12wanted_round16symbol_animation6HandleNCINvMB8_SB17_20sort_unstable_by_keymNCNvMs2_B19_INtB19_7SymbolsKj300_Kj40_Kj80_Kj10_E6mappeds_0E0ECshBJVZGvD1wE_25wanted_symbol_owner_check:
	entry	a1, 272
	s32i	a6, a1, 84
	mov.n	a6, a2
	mov.n	a2, a3
	movi.n	a9, 33
	movi.n	a8, -1
	s32i	a8, a1, 104
	s32i	a9, a1, 92
	bltu	a2, a9, .LBB7_1
	j	.LBB7_23
.LBB7_1:
	bgeui	a2, 2, .LBB7_2
	j	.LBB7_78
.LBB7_2:
	srli	a8, a2, 1
	movi.n	a9, 18
	mov.n	a12, a2
	s32i	a9, a1, 88
	bltu	a2, a9, .LBB7_4
	mov.n	a12, a8
.LBB7_4:
	sub	a9, a2, a8
	s32i	a9, a1, 76
	s32i	a8, a1, 100
	addx4	a8, a8, a6
	s32i	a8, a1, 80
	movi.n	a8, 12
	s32i	a8, a1, 92
	movi.n	a8, 13
	s32i.n	a8, a1, 4
	mov.n	a8, a6
	s32i.n	a2, a1, 8
	s32i	a6, a1, 84
.LBB7_5:
	mov.n	a14, a8
	l32i	a8, a1, 92
	bltu	a8, a12, .LBB7_6
	j	.LBB7_7
.LBB7_6:
	l32i.n	a8, a14, 12
	s32i	a8, a1, 64
	l32i.n	a9, a14, 28
	s32i.n	a9, a1, 52
	maxu	a8, a9, a8
	s32i	a8, a1, 68
	l32i.n	a9, a14, 8
	s32i.n	a9, a1, 40
	l32i.n	a10, a14, 36
	s32i.n	a10, a1, 32
	maxu	a9, a10, a9
	s32i	a9, a1, 72
	maxu	a9, a9, a8
	l32i.n	a8, a14, 24
	s32i.n	a8, a1, 36
	l32i.n	a10, a14, 32
	s32i.n	a10, a1, 28
	maxu	a8, a10, a8
	s32i.n	a8, a1, 56
	l32i.n	a10, a14, 4
	s32i.n	a10, a1, 16
	l32i.n	a11, a14, 40
	maxu	a10, a11, a10
	s32i.n	a10, a1, 60
	s32i	a12, a1, 96
	maxu	a12, a10, a8
	maxu	a7, a12, a9
	l32i.n	a4, a14, 0
	l32i.n	a15, a14, 48
	maxu	a8, a15, a4
	s32i.n	a8, a1, 12
	l32i.n	a6, a14, 20
	l32i.n	a10, a14, 44
	maxu	a13, a10, a6
	l32i.n	a5, a14, 16
	maxu	a2, a13, a5
	maxu	a8, a8, a2
	maxu	a3, a8, a7
	s32i.n	a3, a14, 48
	minu	a9, a12, a9
	s32i.n	a9, a1, 24
	minu	a10, a10, a6
	s32i.n	a10, a1, 20
	maxu	a9, a9, a10
	s32i.n	a9, a1, 44
	minu	a8, a8, a7
	s32i.n	a8, a1, 48
	maxu	a6, a8, a9
	l32i.n	a8, a1, 40
	l32i.n	a9, a1, 32
	minu	a12, a9, a8
	l32i	a8, a1, 64
	l32i.n	a9, a1, 52
	minu	a3, a9, a8
	maxu	a8, a3, a12
	s32i.n	a8, a1, 40
	l32i.n	a9, a1, 16
	minu	a11, a11, a9
	l32i.n	a9, a1, 36
	l32i.n	a10, a1, 28
	minu	a10, a10, a9
	maxu	a9, a10, a11
	s32i.n	a9, a1, 36
	maxu	a8, a9, a8
	s32i	a8, a1, 64
	minu	a15, a15, a4
	minu	a13, a13, a5
	maxu	a9, a13, a15
	s32i.n	a9, a1, 52
	maxu	a4, a8, a9
	l32i	a8, a1, 72
	l32i	a9, a1, 68
	minu	a7, a8, a9
	s32i.n	a7, a1, 32
	l32i.n	a8, a1, 60
	l32i.n	a9, a1, 56
	minu	a8, a8, a9
	s32i.n	a8, a1, 60
	maxu	a9, a8, a7
	s32i	a9, a1, 72
	l32i.n	a8, a1, 12
	minu	a2, a8, a2
	maxu	a8, a2, a9
	maxu	a9, a8, a4
	mov.n	a5, a6
	maxu	a6, a9, a5
	s32i.n	a6, a14, 44
	minu	a10, a10, a11
	s32i.n	a10, a1, 28
	minu	a12, a3, a12
	minu	a6, a12, a10
	l32i.n	a10, a1, 24
	l32i.n	a11, a1, 20
	minu	a3, a10, a11
	minu	a13, a13, a15
	minu	a15, a3, a13
	minu	a10, a6, a15
	s32i.n	a10, a14, 0
	minu	a11, a8, a4
	s32i.n	a11, a1, 56
	l32i.n	a8, a1, 48
	l32i.n	a10, a1, 44
	minu	a4, a8, a10
	maxu	a7, a4, a11
	minu	a10, a9, a5
	maxu	a5, a10, a7
	s32i.n	a5, a14, 40
	l32i.n	a8, a1, 40
	l32i.n	a9, a1, 36
	minu	a5, a9, a8
	l32i	a8, a1, 72
	minu	a2, a2, a8
	minu	a8, a2, a5
	s32i	a8, a1, 68
	maxu	a9, a6, a15
	s32i	a9, a1, 72
	minu	a9, a8, a9
	s32i.n	a9, a1, 48
	l32i.n	a8, a1, 32
	l32i.n	a11, a1, 60
	minu	a11, a11, a8
	l32i	a8, a1, 64
	l32i.n	a15, a1, 52
	minu	a8, a8, a15
	minu	a15, a11, a8
	s32i	a15, a1, 64
	l32i.n	a6, a1, 28
	maxu	a12, a12, a6
	maxu	a13, a3, a13
	minu	a3, a13, a12
	minu	a15, a15, a3
	minu	a6, a15, a9
	s32i.n	a6, a14, 4
	minu	a10, a10, a7
	maxu	a8, a11, a8
	maxu	a9, a2, a5
	l32i.n	a2, a1, 8
	maxu	a11, a9, a8
	l32i.n	a7, a1, 56
	minu	a6, a4, a7
	maxu	a12, a13, a12
	maxu	a13, a6, a12
	maxu	a5, a11, a13
	maxu	a4, a10, a5
	s32i.n	a4, a14, 36
	minu	a10, a10, a5
	s32i.n	a10, a14, 32
	minu	a10, a11, a13
	minu	a8, a9, a8
	minu	a9, a6, a12
	maxu	a11, a8, a9
	maxu	a12, a11, a10
	s32i.n	a12, a14, 28
	l32i.n	a12, a1, 48
	maxu	a12, a15, a12
	l32i	a13, a1, 72
	l32i	a15, a1, 68
	maxu	a13, a15, a13
	l32i	a15, a1, 64
	maxu	a15, a15, a3
	minu	a7, a15, a13
	minu	a6, a7, a12
	s32i.n	a6, a14, 8
	maxu	a13, a15, a13
	minu	a8, a8, a9
	maxu	a9, a8, a13
	minu	a10, a11, a10
	maxu	a11, a10, a9
	s32i.n	a11, a14, 24
	minu	a9, a10, a9
	s32i.n	a9, a14, 20
	maxu	a9, a7, a12
	l32i	a12, a1, 96
	minu	a8, a8, a13
	maxu	a10, a8, a9
	s32i.n	a10, a14, 16
	minu	a8, a8, a9
	s32i.n	a8, a14, 12
	l32i.n	a9, a1, 4
	j	.LBB7_10
.LBB7_7:
	movi.n	a8, 8
	bltu	a8, a12, .LBB7_8
	j	.LBB7_9
.LBB7_8:
	l32i.n	a8, a14, 0
	l32i.n	a9, a14, 12
	minu	a5, a9, a8
	s32i	a12, a1, 96
	l32i.n	a12, a14, 4
	l32i.n	a13, a14, 28
	maxu	a11, a13, a12
	maxu	a10, a11, a5
	s32i.n	a10, a1, 60
	maxu	a8, a9, a8
	l32i.n	a15, a14, 16
	l32i.n	a7, a14, 32
	maxu	a6, a7, a15
	maxu	a9, a6, a8
	s32i	a9, a1, 64
	maxu	a9, a9, a10
	s32i.n	a9, a1, 52
	minu	a6, a6, a8
	minu	a12, a13, a12
	maxu	a4, a6, a12
	s32i	a4, a1, 68
	l32i.n	a13, a14, 8
	l32i.n	a3, a14, 20
	maxu	a2, a3, a13
	l32i.n	a10, a14, 24
	maxu	a8, a10, a2
	s32i	a8, a1, 72
	maxu	a8, a8, a4
	s32i.n	a8, a1, 56
	maxu	a4, a9, a8
	s32i.n	a4, a14, 32
	minu	a11, a11, a5
	minu	a13, a3, a13
	minu	a9, a7, a15
	minu	a15, a9, a13
	minu	a7, a15, a11
	minu	a12, a6, a12
	maxu	a13, a9, a13
	minu	a8, a10, a2
	l32i.n	a2, a1, 8
	minu	a6, a8, a13
	minu	a9, a6, a12
	minu	a4, a9, a7
	s32i.n	a4, a14, 0
	l32i	a10, a1, 64
	l32i.n	a5, a1, 60
	minu	a5, a10, a5
	maxu	a8, a8, a13
	maxu	a13, a5, a8
	l32i.n	a10, a1, 56
	l32i.n	a4, a1, 52
	minu	a10, a4, a10
	maxu	a4, a13, a10
	s32i.n	a4, a14, 28
	maxu	a11, a15, a11
	maxu	a12, a6, a12
	maxu	a15, a12, a11
	minu	a8, a5, a8
	l32i	a6, a1, 72
	l32i	a5, a1, 68
	minu	a6, a6, a5
	maxu	a5, a8, a6
	maxu	a4, a5, a15
	minu	a10, a13, a10
	maxu	a13, a10, a4
	s32i.n	a13, a14, 24
	minu	a10, a10, a4
	s32i.n	a10, a14, 20
	minu	a10, a12, a11
	minu	a8, a8, a6
	maxu	a11, a8, a10
	minu	a12, a5, a15
	maxu	a13, a12, a11
	s32i.n	a13, a14, 16
	minu	a11, a12, a11
	l32i	a12, a1, 96
	s32i.n	a11, a14, 12
	maxu	a9, a9, a7
	minu	a8, a8, a10
	maxu	a10, a8, a9
	s32i.n	a10, a14, 8
	minu	a8, a8, a9
	s32i.n	a8, a14, 4
	movi.n	a9, 9
	j	.LBB7_10
.LBB7_9:
	movi.n	a9, 1
.LBB7_10:
	bgeu	a12, a9, .LBB7_11
	j	.LBB7_102
.LBB7_11:
	bne	a9, a12, .LBB7_14
.LBB7_12:
	l32i	a8, a1, 88
	bgeu	a2, a8, .LBB7_13
	j	.LBB7_78
.LBB7_13:
	l32i	a12, a1, 76
	l32i	a10, a1, 80
	mov.n	a8, a10
	l32i	a11, a1, 84
	bne	a14, a11, .LBB7_103
	j	.LBB7_5
.LBB7_103:
	j	.LBB7_79
.LBB7_14:
	addx4	a15, a12, a14
	addx4	a7, a9, a14
	_slli	a6, a9, 2
	j	.LBB7_18
.LBB7_15:
	mov.n	a8, a14
.LBB7_16:
	s32i.n	a10, a8, 0
.LBB7_17:
	addi.n	a6, a6, 4
	addi.n	a7, a7, 4
	beq	a7, a15, .LBB7_12
.LBB7_18:
	l32i.n	a10, a7, 0
	addi	a8, a7, -4
	l32i.n	a8, a8, 0
	bgeu	a10, a8, .LBB7_17
	mov.n	a9, a6
.LBB7_20:
	add.n	a11, a14, a9
	s32i.n	a8, a11, 0
	beqi	a9, 4, .LBB7_15
	addi	a8, a11, -8
	l32i.n	a8, a8, 0
	addi	a9, a9, -4
	bltu	a10, a8, .LBB7_20
	add.n	a8, a14, a9
	j	.LBB7_16
.LBB7_23:
	movi.n	a8, 1
	s32i	a8, a1, 96
	movi.n	a8, 28
	s32i	a8, a1, 88
	movi.n	a8, 0
	s32i	a8, a1, 100
	j	.LBB7_25
.LBB7_24:
	l32i	a8, a1, 92
	bgeu	a2, a8, .LBB7_25
	j	.LBB7_1
.LBB7_25:
	beqz	a5, .LBB7_77
	srli	a13, a2, 3
	l32i	a8, a1, 88
	mull	a8, a13, a8
	add.n	a12, a6, a8
	_slli	a8, a13, 4
	add.n	a11, a6, a8
	bgeui	a2, 64, .LBB7_32
	l32i.n	a8, a12, 0
	l32i.n	a14, a11, 0
	l32i	a13, a1, 96
	bgeu	a14, a8, .LBB7_33
	l32i.n	a10, a6, 0
	l32i	a9, a1, 96
	bgeu	a10, a14, .LBB7_34
.LBB7_29:
	xor	a13, a9, a13
	l32i	a14, a1, 100
	beq	a13, a14, .LBB7_35
.LBB7_30:
	l32i	a11, a1, 96
	bgeu	a10, a8, .LBB7_36
.LBB7_31:
	xor	a8, a9, a11
	mov.n	a10, a6
	l32i	a9, a1, 100
	beq	a8, a9, .LBB7_37
	j	.LBB7_38
.LBB7_32:
	l32r	a8, .LCPI7_0
	mov.n	a10, a6
	callx8	a8
	j	.LBB7_38
.LBB7_33:
	l32i	a13, a1, 100
	l32i.n	a10, a6, 0
	l32i	a9, a1, 96
	bltu	a10, a14, .LBB7_29
.LBB7_34:
	l32i	a9, a1, 100
	xor	a13, a9, a13
	l32i	a14, a1, 100
	bne	a13, a14, .LBB7_30
.LBB7_35:
	mov.n	a12, a11
	l32i	a11, a1, 96
	bltu	a10, a8, .LBB7_31
.LBB7_36:
	l32i	a11, a1, 100
	xor	a8, a9, a11
	mov.n	a10, a6
	l32i	a9, a1, 100
	bne	a8, a9, .LBB7_38
.LBB7_37:
	mov.n	a10, a12
.LBB7_38:
	addi.n	a5, a5, -1
	sub	a8, a10, a6
	add.n	a9, a6, a8
	addx4	a8, a2, a6
	beqz	a4, .LBB7_47
	l32i.n	a11, a9, 0
	l32i.n	a12, a6, 0
	l32i.n	a10, a4, 0
	bltu	a10, a11, .LBB7_48
	addi.n	a13, a6, 8
	addi.n	a10, a6, 4
	s32i.n	a11, a6, 0
	s32i.n	a12, a9, 0
	addi	a14, a8, -4
	l32i.n	a9, a6, 0
	l32i.n	a11, a6, 4
	bltu	a13, a14, .LBB7_41
	j	.LBB7_66
.LBB7_41:
	movi.n	a15, 0
	mov.n	a12, a15
	j	.LBB7_43
.LBB7_42:
	add.n	a12, a12, a7
	addi.n	a13, a13, 8
	bltu	a13, a14, .LBB7_43
	j	.LBB7_67
.LBB7_43:
	addx4	a7, a12, a10
	l32i.n	a4, a7, 0
	addi	a3, a13, -4
	s32i.n	a4, a3, 0
	l32i.n	a3, a13, 0
	s32i.n	a3, a7, 0
	movi.n	a7, 1
	mov.n	a4, a7
	bgeu	a9, a3, .LBB7_45
	mov.n	a4, a15
.LBB7_45:
	add.n	a12, a12, a4
	addx4	a4, a12, a10
	l32i.n	a3, a4, 0
	s32i.n	a3, a13, 0
	l32i.n	a3, a13, 4
	s32i.n	a3, a4, 0
	bgeu	a9, a3, .LBB7_42
	mov.n	a7, a15
	j	.LBB7_42
.LBB7_47:
	l32i.n	a11, a9, 0
	l32i.n	a12, a6, 0
.LBB7_48:
	s32i.n	a11, a6, 0
	s32i.n	a12, a9, 0
	addi	a14, a8, -4
	addi.n	a13, a6, 8
	addi.n	a11, a6, 4
	l32i.n	a9, a6, 0
	l32i.n	a10, a6, 4
	bgeu	a13, a14, .LBB7_55
	s32i	a5, a1, 80
	mov.n	a5, a6
	mov.n	a6, a2
	movi.n	a15, 0
	mov.n	a12, a15
	j	.LBB7_51
.LBB7_50:
	add.n	a12, a12, a7
	addi.n	a13, a13, 8
	bgeu	a13, a14, .LBB7_56
.LBB7_51:
	addx4	a7, a12, a11
	l32i.n	a3, a7, 0
	addi	a2, a13, -4
	s32i.n	a3, a2, 0
	l32i.n	a2, a13, 0
	s32i.n	a2, a7, 0
	movi.n	a7, 1
	mov.n	a3, a7
	bltu	a2, a9, .LBB7_53
	mov.n	a3, a15
.LBB7_53:
	add.n	a12, a12, a3
	addx4	a3, a12, a11
	l32i.n	a2, a3, 0
	s32i.n	a2, a13, 0
	l32i.n	a2, a13, 4
	s32i.n	a2, a3, 0
	bltu	a2, a9, .LBB7_50
	mov.n	a7, a15
	j	.LBB7_50
.LBB7_55:
	movi.n	a12, 0
	mov.n	a14, a11
	bne	a13, a8, .LBB7_58
	j	.LBB7_61
.LBB7_56:
	addi	a14, a13, -4
	mov.n	a2, a6
	mov.n	a6, a5
	l32i	a5, a1, 80
	bne	a13, a8, .LBB7_58
	j	.LBB7_61
.LBB7_57:
	movi.n	a13, 0
	add.n	a12, a12, a13
	addi.n	a13, a15, 4
	mov.n	a14, a15
	beq	a13, a8, .LBB7_60
.LBB7_58:
	mov.n	a15, a13
	addx4	a13, a12, a11
	l32i.n	a7, a13, 0
	l32i.n	a3, a15, 0
	s32i.n	a7, a14, 0
	s32i.n	a3, a13, 0
	bgeu	a3, a9, .LBB7_57
	movi.n	a13, 1
	add.n	a12, a12, a13
	addi.n	a13, a15, 4
	mov.n	a14, a15
	bne	a13, a8, .LBB7_58
.LBB7_60:
	addi	a14, a13, -4
.LBB7_61:
	addx4	a8, a12, a11
	l32i.n	a11, a8, 0
	s32i.n	a11, a14, 0
	s32i.n	a10, a8, 0
	bltu	a10, a9, .LBB7_63
	movi.n	a8, 0
	j	.LBB7_64
.LBB7_63:
	movi.n	a8, 1
.LBB7_64:
	add.n	a7, a12, a8
	bltu	a7, a2, .LBB7_65
	j	.LBB7_102
.LBB7_65:
	addx4	a3, a7, a6
	l32i.n	a8, a3, 0
	l32i.n	a9, a6, 0
	s32i.n	a8, a6, 0
	s32i.n	a9, a3, 0
	l32r	a8, .LCPI7_1
	mov.n	a10, a6
	mov.n	a11, a7
	mov.n	a12, a4
	mov.n	a13, a5
	l32i	a14, a1, 84
	callx8	a8
	l32i	a8, a1, 104
	xor	a8, a7, a8
	add.n	a2, a2, a8
	addi.n	a6, a3, 4
	mov.n	a4, a3
	j	.LBB7_24
.LBB7_66:
	movi.n	a12, 0
	mov.n	a14, a10
	bne	a13, a8, .LBB7_69
	j	.LBB7_72
.LBB7_67:
	addi	a14, a13, -4
	bne	a13, a8, .LBB7_69
	j	.LBB7_72
.LBB7_68:
	movi.n	a13, 0
	add.n	a12, a12, a13
	addi.n	a13, a15, 4
	mov.n	a14, a15
	beq	a13, a8, .LBB7_71
.LBB7_69:
	mov.n	a15, a13
	addx4	a13, a12, a10
	l32i.n	a7, a13, 0
	l32i.n	a4, a15, 0
	s32i.n	a7, a14, 0
	s32i.n	a4, a13, 0
	bltu	a9, a4, .LBB7_68
	movi.n	a13, 1
	add.n	a12, a12, a13
	addi.n	a13, a15, 4
	mov.n	a14, a15
	bne	a13, a8, .LBB7_69
.LBB7_71:
	addi	a14, a13, -4
.LBB7_72:
	addx4	a8, a12, a10
	l32i.n	a10, a8, 0
	s32i.n	a10, a14, 0
	s32i.n	a11, a8, 0
	bgeu	a9, a11, .LBB7_74
	movi.n	a8, 0
	j	.LBB7_75
.LBB7_74:
	movi.n	a8, 1
.LBB7_75:
	add.n	a8, a12, a8
	bltu	a8, a2, .LBB7_76
	j	.LBB7_102
.LBB7_76:
	addx4	a9, a8, a6
	l32i.n	a10, a9, 0
	l32i.n	a11, a6, 0
	s32i.n	a10, a6, 0
	s32i.n	a11, a9, 0
	addi.n	a8, a8, 1
	addx4	a6, a8, a6
	sub	a2, a2, a8
	movi.n	a4, 0
	j	.LBB7_24
.LBB7_77:
	l32r	a8, .LCPI7_2
	mov.n	a10, a6
	mov.n	a11, a2
	callx8	a8
.LBB7_78:
	retw.n
.LBB7_79:
	movi.n	a8, -4
	addx4	a14, a2, a8
	add.n	a2, a11, a14
	addi	a13, a10, -4
	addi	a12, a1, 108
	movi.n	a15, 0
	movi.n	a7, 1
	j	.LBB7_81
.LBB7_80:
	addx4	a11, a6, a11
	addx4	a10, a4, a10
	addx4	a13, a8, a13
	addx4	a2, a3, a2
	l32i	a8, a1, 100
	addi.n	a8, a8, -1
	addi	a14, a14, -4
	addi.n	a12, a12, 4
	s32i	a8, a1, 100
	beqz	a8, .LBB7_89
.LBB7_81:
	l32i.n	a3, a11, 0
	l32i.n	a8, a10, 0
	minu	a9, a8, a3
	s32i.n	a9, a12, 0
	addi	a9, a1, 108
	add.n	a6, a9, a14
	l32i.n	a9, a13, 0
	l32i.n	a5, a2, 0
	maxu	a4, a5, a9
	s32i.n	a4, a6, 0
	mov.n	a6, a7
	bltu	a8, a3, .LBB7_85
	mov.n	a4, a7
	bgeu	a8, a3, .LBB7_86
.LBB7_83:
	l32i	a8, a1, 104
	bgeu	a5, a9, .LBB7_87
.LBB7_84:
	l32i	a3, a1, 104
	bgeu	a5, a9, .LBB7_80
	j	.LBB7_88
.LBB7_85:
	mov.n	a6, a15
	mov.n	a4, a7
	bltu	a8, a3, .LBB7_83
.LBB7_86:
	mov.n	a4, a15
	l32i	a8, a1, 104
	bltu	a5, a9, .LBB7_84
.LBB7_87:
	mov.n	a8, a15
	l32i	a3, a1, 104
	bgeu	a5, a9, .LBB7_80
.LBB7_88:
	mov.n	a3, a15
	j	.LBB7_80
.LBB7_89:
	movi.n	a14, 1
	l32i.n	a8, a1, 8
	and	a8, a8, a14
	addi.n	a9, a13, 4
	bnez	a8, .LBB7_91
	mov.n	a13, a10
	l32i	a10, a1, 84
	j	.LBB7_98
.LBB7_91:
	mov.n	a8, a11
	bltu	a11, a9, .LBB7_93
	mov.n	a8, a10
.LBB7_93:
	mov.n	a13, a10
	l32i.n	a8, a8, 0
	s32i.n	a8, a12, 0
	movi.n	a12, 0
	mov.n	a8, a14
	bgeu	a11, a9, .LBB7_95
	mov.n	a8, a12
.LBB7_95:
	l32i	a10, a1, 84
	bltu	a11, a9, .LBB7_97
	mov.n	a14, a12
.LBB7_97:
	addx4	a13, a8, a13
	addx4	a11, a14, a11
.LBB7_98:
	bne	a11, a9, .LBB7_101
	addi.n	a8, a2, 4
	bne	a13, a8, .LBB7_101
	l32i.n	a8, a1, 8
	_slli	a12, a8, 2
	addi	a11, a1, 108
	l32r	a8, .LCPI7_3
	callx8	a8
	retw.n
.LBB7_101:
	l32r	a8, .LCPI7_4
	callx8	a8
.LBB7_102:
	ill.n
.Lfunc_end7:
	.size	_RINvNtNtNtNtCsl0oeNk2RCTH_4core5slice4sort8unstable9quicksort9quicksortNtNtCsjJ35ykBksse_12wanted_round16symbol_animation6HandleNCINvMB8_SB17_20sort_unstable_by_keymNCNvMs2_B19_INtB19_7SymbolsKj300_Kj40_Kj80_Kj10_E6mappeds_0E0ECshBJVZGvD1wE_25wanted_symbol_owner_check, .Lfunc_end7-_RINvNtNtNtNtCsl0oeNk2RCTH_4core5slice4sort8unstable9quicksort9quicksortNtNtCsjJ35ykBksse_12wanted_round16symbol_animation6HandleNCINvMB8_SB17_20sort_unstable_by_keymNCNvMs2_B19_INtB19_7SymbolsKj300_Kj40_Kj80_Kj10_E6mappeds_0E0ECshBJVZGvD1wE_25wanted_symbol_owner_check

	.literal_position
	.literal .LCPI8_0, __eqdf2
	.literal .LCPI8_1, 131072
	.literal .LCPI8_2, 262145
	.literal .LCPI8_3, __eqdf2
	.section	.text._RINvNtNtNtNtCsl0oeNk2RCTH_4core5slice4sort8unstable9quicksort9quicksortNtNtCsjJ35ykBksse_12wanted_round16symbol_animation6HandleNCINvMB8_SB17_20sort_unstable_by_keymNCNvMs2_B19_INtB19_7SymbolsKj300_Kj40_Kj80_Kj10_E6mappeds_0E0ECshBJVZGvD1wE_25wanted_symbol_owner_check,"ax",@progbits
	.section	.text._RNvMs1_NtCsjJ35ykBksse_12wanted_round16symbol_animationNtB5_4Node5scale,"ax",@progbits
	.p2align	2
	.type	_RNvMs1_NtCsjJ35ykBksse_12wanted_round16symbol_animationNtB5_4Node5scale,@function
_RNvMs1_NtCsjJ35ykBksse_12wanted_round16symbol_animationNtB5_4Node5scale:
	entry	a1, 32
	l32i.n	a10, a2, 0
	l32i.n	a11, a2, 4
	l32i.n	a7, a3, 0
	l32i.n	a6, a3, 4
	l32r	a8, .LCPI8_0
	mov.n	a12, a7
	mov.n	a13, a6
	callx8	a8
	movi.n	a5, 1
	beqz	a10, .LBB8_3
	l32i.n	a8, a2, 44
	or	a9, a8, a5
	s32i.n	a9, a2, 44
	l32r	a9, .LCPI8_1
	and	a9, a8, a9
	beqz	a9, .LBB8_3
	l32r	a9, .LCPI8_2
	or	a8, a8, a9
	s32i.n	a8, a2, 44
.LBB8_3:
	s32i.n	a7, a2, 0
	s32i.n	a6, a2, 4
	l32i.n	a10, a2, 8
	l32i.n	a11, a2, 12
	l32i.n	a7, a3, 8
	l32i.n	a6, a3, 12
	l32r	a8, .LCPI8_3
	mov.n	a12, a7
	mov.n	a13, a6
	callx8	a8
	beqz	a10, .LBB8_6
	l32i.n	a8, a2, 44
	or	a9, a8, a5
	s32i.n	a9, a2, 44
	l32r	a9, .LCPI8_1
	and	a9, a8, a9
	beqz	a9, .LBB8_6
	l32r	a9, .LCPI8_2
	or	a8, a8, a9
	s32i.n	a8, a2, 44
.LBB8_6:
	s32i.n	a7, a2, 8
	s32i.n	a6, a2, 12
	retw.n
.Lfunc_end8:
	.size	_RNvMs1_NtCsjJ35ykBksse_12wanted_round16symbol_animationNtB5_4Node5scale, .Lfunc_end8-_RNvMs1_NtCsjJ35ykBksse_12wanted_round16symbol_animationNtB5_4Node5scale

	.literal_position
	.literal .LCPI9_0, __eqdf2
	.literal .LCPI9_1, 131072
	.literal .LCPI9_2, 262145
	.literal .LCPI9_3, __eqdf2
	.literal .LCPI9_4, __eqdf2
	.section	.text._RNvMs1_NtCsjJ35ykBksse_12wanted_round16symbol_animationNtB5_4Node5scale,"ax",@progbits
	.section	.text._RNvMs1_NtCsjJ35ykBksse_12wanted_round16symbol_animationNtB5_4Node6offset,"ax",@progbits
	.p2align	2
	.type	_RNvMs1_NtCsjJ35ykBksse_12wanted_round16symbol_animationNtB5_4Node6offset,@function
_RNvMs1_NtCsjJ35ykBksse_12wanted_round16symbol_animationNtB5_4Node6offset:
	entry	a1, 32
	l32i.n	a10, a2, 16
	l32i.n	a11, a2, 20
	l32i.n	a7, a3, 0
	l32i.n	a6, a3, 4
	l32r	a8, .LCPI9_0
	mov.n	a12, a7
	mov.n	a13, a6
	callx8	a8
	movi.n	a5, 1
	beqz	a10, .LBB9_3
	l32i.n	a8, a2, 40
	or	a9, a8, a5
	s32i.n	a9, a2, 40
	l32r	a9, .LCPI9_1
	and	a9, a8, a9
	beqz	a9, .LBB9_3
	l32r	a9, .LCPI9_2
	or	a8, a8, a9
	s32i.n	a8, a2, 40
.LBB9_3:
	s32i.n	a7, a2, 16
	s32i.n	a6, a2, 20
	l32i.n	a10, a2, 24
	l32i.n	a11, a2, 28
	l32i.n	a7, a3, 8
	l32i.n	a6, a3, 12
	l32r	a8, .LCPI9_3
	mov.n	a12, a7
	mov.n	a13, a6
	callx8	a8
	beqz	a10, .LBB9_6
	l32i.n	a8, a2, 40
	or	a9, a8, a5
	s32i.n	a9, a2, 40
	l32r	a9, .LCPI9_1
	and	a9, a8, a9
	beqz	a9, .LBB9_6
	l32r	a9, .LCPI9_2
	or	a8, a8, a9
	s32i.n	a8, a2, 40
.LBB9_6:
	s32i.n	a7, a2, 24
	s32i.n	a6, a2, 28
	l32i.n	a10, a2, 32
	l32i.n	a11, a2, 36
	l32i.n	a7, a3, 16
	l32i.n	a6, a3, 20
	l32r	a8, .LCPI9_4
	mov.n	a12, a7
	mov.n	a13, a6
	callx8	a8
	beqz	a10, .LBB9_9
	l32i.n	a8, a2, 40
	or	a9, a8, a5
	s32i.n	a9, a2, 40
	l32r	a9, .LCPI9_1
	and	a9, a8, a9
	beqz	a9, .LBB9_9
	l32r	a9, .LCPI9_2
	or	a8, a8, a9
	s32i.n	a8, a2, 40
.LBB9_9:
	s32i.n	a7, a2, 32
	s32i.n	a6, a2, 36
	retw.n
.Lfunc_end9:
	.size	_RNvMs1_NtCsjJ35ykBksse_12wanted_round16symbol_animationNtB5_4Node6offset, .Lfunc_end9-_RNvMs1_NtCsjJ35ykBksse_12wanted_round16symbol_animationNtB5_4Node6offset

	.literal_position
	.literal .LCPI10_0, 2147483647
	.literal .LCPI10_1, 2146435072
	.literal .LCPI10_2, 2146435071
	.literal .LCPI10_3, 1048575
	.literal .LCPI10_4, -1048576
	.literal .LCPI10_5, 2145386496
	.literal .LCPI10_6, __muldf3
	.literal .LCPI10_7, -4194304
	.literal .LCPI10_8, 1105199103
	.literal .LCPI10_9, __gtdf2
	.literal .LCPI10_10, -1042284544
	.literal .LCPI10_11, __ltdf2
	.literal .LCPI10_12, __muldf3
	.literal .LCPI10_13, __gtdf2
	.literal .LCPI10_14, __ltdf2
	.section	.text._RNvMs1_NtCsjJ35ykBksse_12wanted_round16symbol_animationNtB5_4Node6offset,"ax",@progbits
	.section	.text._RNvMs2_NtCsjJ35ykBksse_12wanted_round16symbol_animationINtB5_7SymbolsKj300_Kj40_Kj80_Kj10_E4clipCshBJVZGvD1wE_25wanted_symbol_owner_check,"ax",@progbits
	.p2align	2
	.type	_RNvMs2_NtCsjJ35ykBksse_12wanted_round16symbol_animationINtB5_7SymbolsKj300_Kj40_Kj80_Kj10_E4clipCshBJVZGvD1wE_25wanted_symbol_owner_check,@function
_RNvMs2_NtCsjJ35ykBksse_12wanted_round16symbol_animationINtB5_7SymbolsKj300_Kj40_Kj80_Kj10_E4clipCshBJVZGvD1wE_25wanted_symbol_owner_check:
	entry	a1, 144
	l32i.n	a8, a3, 20
	bgeu	a4, a8, .LBB10_7
	movi.n	a6, 56
	l32i.n	a8, a3, 28
	bgeu	a4, a8, .LBB10_6
	mull	a8, a4, a6
	l32i.n	a9, a3, 16
	add.n	a11, a9, a8
	l32i.n	a15, a11, 20
	movi.n	a10, 0
	bge	a10, a15, .LBB10_6
	l32i.n	a14, a11, 4
	l32i.n	a13, a11, 0
	movi.n	a8, 48
	mull	a8, a4, a8
	l32i.n	a9, a3, 24
	add.n	a12, a9, a8
	l32i.n	a8, a12, 36
	movi.n	a9, 1
	s32i	a13, a1, 96
	and	a13, a13, a9
	addi.n	a5, a15, -1
	s32i	a14, a1, 92
	beq	a13, a10, .LBB10_5
	min	a5, a14, a5
.LBB10_5:
	l32r	a13, .LCPI10_0
	s32i	a8, a1, 100
	and	a13, a8, a13
	l32r	a14, .LCPI10_1
	blt	a13, a14, .LBB10_9
.LBB10_6:
	movi.n	a8, 6
	s8i	a8, a2, 0
	movi.n	a4, -1
	j	.LBB10_8
.LBB10_7:
	movi.n	a8, 6
	s8i	a8, a2, 0
	movi.n	a4, -1
	movi.n	a6, 56
.LBB10_8:
	mov.n	a3, a4
	add.n	a8, a2, a6
	s32i.n	a3, a8, 4
	s32i.n	a4, a8, 0
	retw.n
.LBB10_9:
	l32i.n	a8, a11, 44
	s32i	a8, a1, 88
	l32i.n	a8, a11, 40
	s32i	a8, a1, 104
	l32i.n	a8, a11, 36
	s32i.n	a8, a1, 56
	l32i.n	a8, a11, 32
	s32i.n	a8, a1, 52
	l32i.n	a8, a11, 28
	s32i	a8, a1, 68
	l32i.n	a8, a11, 24
	s32i.n	a8, a1, 60
	l32i.n	a8, a11, 12
	s32i.n	a8, a1, 44
	l32i.n	a8, a11, 8
	s32i.n	a8, a1, 40
	l32i.n	a8, a11, 52
	s32i.n	a8, a1, 36
	l32i.n	a8, a11, 48
	s32i	a8, a1, 64
	l32i.n	a7, a11, 16
	l32i.n	a3, a12, 44
	l32i.n	a4, a12, 40
	l32i.n	a8, a12, 32
	s32i.n	a8, a1, 48
	l32i.n	a8, a12, 28
	s32i	a8, a1, 80
	l32i.n	a8, a12, 24
	s32i.n	a8, a1, 28
	l32i.n	a8, a12, 20
	s32i	a8, a1, 76
	l32i.n	a8, a12, 16
	s32i.n	a8, a1, 24
	l32i.n	a8, a12, 12
	s32i	a8, a1, 72
	l32i.n	a8, a12, 8
	s32i.n	a8, a1, 20
	l32i.n	a8, a12, 4
	s32i.n	a8, a1, 32
	l32i.n	a8, a12, 0
	s32i.n	a8, a1, 16
	and	a11, a8, a9
	beqz	a11, .LBB10_17
	s32i	a5, a1, 84
	mov.n	a8, a15
	l32r	a13, .LCPI10_0
	l32i	a11, a1, 80
	and	a5, a11, a13
	movi.n	a15, 0
	movi.n	a12, 1
	l32r	a14, .LCPI10_2
	mov.n	a11, a12
	blt	a14, a5, .LBB10_12
	mov.n	a11, a15
.LBB10_12:
	l32i	a5, a1, 76
	and	a5, a5, a13
	blt	a14, a5, .LBB10_14
	mov.n	a12, a15
.LBB10_14:
	l32i	a15, a1, 72
	and	a13, a15, a13
	mov.n	a15, a8
	l32i	a5, a1, 84
	bge	a14, a13, .LBB10_15
	j	.LBB10_6
.LBB10_15:
	movi.n	a13, 1
	and	a12, a12, a13
	bnez	a12, .LBB10_6
	and	a11, a11, a13
	bnez	a11, .LBB10_6
.LBB10_17:
	_slli	a11, a15, 3
.LBB10_18:
	bne	a11, a10, .LBB10_19
	j	.LBB10_6
.LBB10_19:
	add.n	a12, a7, a10
	l32i.n	a12, a12, 0
	addi.n	a10, a10, 8
	beqz	a12, .LBB10_18
	s32i	a5, a1, 84
	s32i.n	a15, a1, 4
	movi.n	a10, 0
	mov.n	a12, a9
	l32i	a8, a1, 104
	beq	a8, a10, .LBB10_22
	mov.n	a12, a10
.LBB10_22:
	l32r	a11, .LCPI10_0
	l32i	a8, a1, 88
	and	a11, a8, a11
	sub	a13, a11, a12
	l32r	a15, .LCPI10_3
	mov.n	a5, a9
	bltu	a13, a15, .LBB10_26
	mov.n	a5, a10
	mov.n	a12, a9
	l32i	a8, a1, 104
	beq	a8, a10, .LBB10_27
.LBB10_24:
	mov.n	a14, a12
	beq	a13, a15, .LBB10_28
.LBB10_25:
	mov.n	a14, a5
	mov.n	a5, a9
	l32i	a8, a1, 88
	bge	a8, a10, .LBB10_29
	j	.LBB10_30
.LBB10_26:
	mov.n	a12, a9
	l32i	a8, a1, 104
	bne	a8, a10, .LBB10_24
.LBB10_27:
	mov.n	a12, a10
	mov.n	a14, a12
	bne	a13, a15, .LBB10_25
.LBB10_28:
	mov.n	a5, a9
	l32i	a8, a1, 88
	blt	a8, a10, .LBB10_30
.LBB10_29:
	mov.n	a5, a10
.LBB10_30:
	s32i.n	a12, a1, 12
	l32i	a8, a1, 104
	or	a13, a8, a11
	mov.n	a15, a9
	beq	a13, a10, .LBB10_32
	mov.n	a15, a10
.LBB10_32:
	s32i.n	a5, a1, 8
	and	a13, a14, a5
	l32r	a14, .LCPI10_1
	xor	a5, a11, a14
	l32i	a8, a1, 104
	or	a12, a8, a5
	mov.n	a5, a9
	beq	a12, a10, .LBB10_46
	mov.n	a5, a10
	or	a15, a15, a13
	mov.n	a13, a9
	bge	a14, a11, .LBB10_47
.LBB10_34:
	or	a15, a15, a5
	l32i.n	a8, a1, 12
	beq	a11, a14, .LBB10_36
.LBB10_35:
	mov.n	a8, a13
.LBB10_36:
	or	a12, a15, a8
	l32r	a13, .LCPI10_4
	add.n	a11, a11, a13
	l32r	a13, .LCPI10_5
	l32i	a14, a1, 84
	l32i.n	a8, a1, 8
	bltu	a11, a13, .LBB10_38
	mov.n	a9, a10
.LBB10_38:
	and	a9, a9, a8
	or	a9, a12, a9
	bnez	a9, .LBB10_6
	l32i	a8, a1, 64
	max	a9, a8, a10
	bge	a14, a9, .LBB10_40
	j	.LBB10_6
.LBB10_40:
	movi.n	a8, 1
	movi.n	a9, 0
	mov.n	a11, a8
	l32i.n	a5, a1, 60
	beq	a5, a9, .LBB10_42
	mov.n	a11, a9
.LBB10_42:
	l32r	a10, .LCPI10_0
	l32i	a12, a1, 68
	and	a10, a12, a10
	sub	a12, a10, a11
	l32r	a14, .LCPI10_3
	mov.n	a15, a8
	bltu	a12, a14, .LBB10_48
	mov.n	a15, a9
	mov.n	a11, a8
	beq	a5, a9, .LBB10_49
.LBB10_44:
	mov.n	a13, a11
	beq	a12, a14, .LBB10_50
.LBB10_45:
	mov.n	a13, a15
	mov.n	a12, a8
	l32i	a14, a1, 68
	bge	a14, a9, .LBB10_51
	j	.LBB10_52
.LBB10_46:
	or	a15, a15, a13
	mov.n	a13, a9
	blt	a14, a11, .LBB10_34
.LBB10_47:
	mov.n	a13, a10
	or	a15, a15, a5
	l32i.n	a8, a1, 12
	bne	a11, a14, .LBB10_35
	j	.LBB10_36
.LBB10_48:
	mov.n	a11, a8
	bne	a5, a9, .LBB10_44
.LBB10_49:
	mov.n	a11, a9
	mov.n	a13, a11
	bne	a12, a14, .LBB10_45
.LBB10_50:
	mov.n	a12, a8
	l32i	a14, a1, 68
	blt	a14, a9, .LBB10_52
.LBB10_51:
	mov.n	a12, a9
.LBB10_52:
	l32r	a14, .LCPI10_1
	xor	a15, a10, a14
	or	a5, a5, a15
	mov.n	a15, a8
	beq	a5, a9, .LBB10_65
	mov.n	a15, a9
	and	a5, a13, a12
	mov.n	a13, a8
	bge	a14, a10, .LBB10_66
.LBB10_54:
	or	a15, a5, a15
	beq	a10, a14, .LBB10_56
.LBB10_55:
	mov.n	a11, a13
.LBB10_56:
	or	a11, a15, a11
	l32r	a13, .LCPI10_4
	add.n	a10, a10, a13
	l32r	a13, .LCPI10_5
	bltu	a10, a13, .LBB10_58
	mov.n	a8, a9
.LBB10_58:
	and	a8, a8, a12
	or	a8, a11, a8
	bnez	a8, .LBB10_6
	movi.n	a8, 1
	mov.n	a11, a8
	l32i.n	a5, a1, 52
	beq	a5, a9, .LBB10_61
	mov.n	a11, a9
.LBB10_61:
	l32r	a10, .LCPI10_0
	l32i.n	a12, a1, 56
	and	a10, a12, a10
	sub	a12, a10, a11
	l32r	a14, .LCPI10_3
	mov.n	a15, a8
	bltu	a12, a14, .LBB10_67
	mov.n	a15, a9
	mov.n	a11, a8
	beq	a5, a9, .LBB10_68
.LBB10_63:
	mov.n	a13, a11
	beq	a12, a14, .LBB10_69
.LBB10_64:
	mov.n	a13, a15
	mov.n	a12, a8
	l32i.n	a14, a1, 56
	bge	a14, a9, .LBB10_70
	j	.LBB10_71
.LBB10_65:
	and	a5, a13, a12
	mov.n	a13, a8
	blt	a14, a10, .LBB10_54
.LBB10_66:
	mov.n	a13, a9
	or	a15, a5, a15
	bne	a10, a14, .LBB10_55
	j	.LBB10_56
.LBB10_67:
	mov.n	a11, a8
	bne	a5, a9, .LBB10_63
.LBB10_68:
	mov.n	a11, a9
	mov.n	a13, a11
	bne	a12, a14, .LBB10_64
.LBB10_69:
	mov.n	a12, a8
	l32i.n	a14, a1, 56
	blt	a14, a9, .LBB10_71
.LBB10_70:
	mov.n	a12, a9
.LBB10_71:
	l32r	a14, .LCPI10_1
	xor	a15, a10, a14
	or	a5, a5, a15
	mov.n	a15, a8
	beq	a5, a9, .LBB10_80
	mov.n	a15, a9
	and	a5, a13, a12
	mov.n	a13, a8
	bge	a14, a10, .LBB10_81
.LBB10_73:
	or	a15, a5, a15
	beq	a10, a14, .LBB10_75
.LBB10_74:
	mov.n	a11, a13
.LBB10_75:
	or	a11, a15, a11
	l32r	a13, .LCPI10_4
	add.n	a10, a10, a13
	l32r	a13, .LCPI10_5
	bltu	a10, a13, .LBB10_77
	mov.n	a8, a9
.LBB10_77:
	and	a8, a8, a12
	or	a8, a11, a8
	bnez	a8, .LBB10_6
	l32r	a8, .LCPI10_6
	l32i.n	a10, a1, 60
	l32i	a11, a1, 68
	l32i.n	a12, a1, 48
	l32i	a13, a1, 100
	callx8	a8
	mov.n	a5, a11
	l32r	a8, .LCPI10_0
	and	a8, a5, a8
	movi.n	a12, 0
	l32r	a9, .LCPI10_2
	s32i	a12, a1, 84
	blt	a9, a8, .LBB10_82
	s32i.n	a12, a1, 8
	j	.LBB10_83
.LBB10_80:
	and	a5, a13, a12
	mov.n	a13, a8
	blt	a14, a10, .LBB10_73
.LBB10_81:
	mov.n	a13, a9
	or	a15, a5, a15
	bne	a10, a14, .LBB10_74
	j	.LBB10_75
.LBB10_82:
	movi.n	a8, 1
	s32i.n	a8, a1, 8
.LBB10_83:
	l32r	a12, .LCPI10_7
	l32r	a13, .LCPI10_8
	l32r	a8, .LCPI10_9
	s32i.n	a10, a1, 12
	mov.n	a11, a5
	callx8	a8
	l32i	a8, a1, 84
	bge	a8, a10, .LBB10_84
	j	.LBB10_6
.LBB10_84:
	movi.n	a12, 0
	l32r	a13, .LCPI10_10
	l32r	a8, .LCPI10_11
	l32i.n	a10, a1, 12
	mov.n	a11, a5
	s32i	a12, a1, 84
	callx8	a8
	bltz	a10, .LBB10_6
	movi.n	a8, 1
	s32i.n	a8, a1, 12
	l32i.n	a9, a1, 8
	and	a8, a9, a8
	bnez	a8, .LBB10_6
	l32r	a8, .LCPI10_12
	l32i.n	a10, a1, 52
	l32i.n	a11, a1, 56
	l32i.n	a12, a1, 48
	l32i	a13, a1, 100
	callx8	a8
	mov.n	a5, a10
	l32r	a8, .LCPI10_0
	and	a8, a11, a8
	l32r	a9, .LCPI10_2
	blt	a9, a8, .LBB10_88
	l32i	a8, a1, 84
	s32i.n	a8, a1, 12
.LBB10_88:
	l32r	a12, .LCPI10_7
	l32r	a13, .LCPI10_8
	l32r	a8, .LCPI10_13
	mov.n	a10, a5
	s32i.n	a11, a1, 8
	callx8	a8
	l32i	a8, a1, 84
	bge	a8, a10, .LBB10_89
	j	.LBB10_6
.LBB10_89:
	movi.n	a12, 0
	l32r	a13, .LCPI10_10
	l32r	a8, .LCPI10_14
	mov.n	a10, a5
	l32i.n	a11, a1, 8
	callx8	a8
	bltz	a10, .LBB10_6
	movi.n	a8, 1
	l32i.n	a9, a1, 12
	and	a8, a9, a8
	bnez	a8, .LBB10_6
	l32i.n	a8, a1, 48
	s32i	a8, a2, 88
	l32i.n	a8, a1, 28
	s32i	a8, a2, 80
	l32i.n	a8, a1, 24
	s32i	a8, a2, 72
	l32i.n	a8, a1, 20
	s32i	a8, a2, 64
	l32i.n	a8, a1, 16
	s32i.n	a8, a2, 56
	l32i	a8, a1, 104
	s32i.n	a8, a2, 40
	l32i.n	a8, a1, 52
	s32i.n	a8, a2, 32
	l32i.n	a8, a1, 60
	s32i.n	a8, a2, 24
	l32i.n	a8, a1, 40
	s32i.n	a8, a2, 8
	l32i.n	a8, a1, 36
	s32i.n	a8, a2, 52
	l32i	a8, a1, 64
	s32i.n	a8, a2, 48
	l32i.n	a8, a1, 4
	s32i.n	a8, a2, 20
	s32i.n	a7, a2, 16
	l32i	a8, a1, 92
	s32i.n	a8, a2, 4
	l32i	a8, a1, 96
	s32i.n	a8, a2, 0
	l32i	a8, a1, 100
	s32i	a8, a2, 92
	l32i	a8, a1, 80
	s32i	a8, a2, 84
	l32i	a8, a1, 76
	s32i	a8, a2, 76
	l32i	a8, a1, 72
	s32i	a8, a2, 68
	l32i.n	a8, a1, 32
	s32i.n	a8, a2, 60
	l32i	a8, a1, 88
	s32i.n	a8, a2, 44
	l32i.n	a8, a1, 56
	s32i.n	a8, a2, 36
	l32i	a8, a1, 68
	s32i.n	a8, a2, 28
	l32i.n	a8, a1, 44
	s32i.n	a8, a2, 12
	movi	a6, 96
	add.n	a8, a2, a6
	s32i.n	a3, a8, 4
	s32i.n	a4, a8, 0
	retw.n
.Lfunc_end10:
	.size	_RNvMs2_NtCsjJ35ykBksse_12wanted_round16symbol_animationINtB5_7SymbolsKj300_Kj40_Kj80_Kj10_E4clipCshBJVZGvD1wE_25wanted_symbol_owner_check, .Lfunc_end10-_RNvMs2_NtCsjJ35ykBksse_12wanted_round16symbol_animationINtB5_7SymbolsKj300_Kj40_Kj80_Kj10_E4clipCshBJVZGvD1wE_25wanted_symbol_owner_check

	.section	.text.wanted_symbol_state_bytes,"ax",@progbits
	.global	wanted_symbol_state_bytes
	.p2align	2
	.type	wanted_symbol_state_bytes,@function
wanted_symbol_state_bytes:
	entry	a1, 32
	movi.n	a2, 48
	retw.n
.Lfunc_end11:
	.size	wanted_symbol_state_bytes, .Lfunc_end11-wanted_symbol_state_bytes

	.literal_position
	.literal .LCPI12_0, 65936
	.section	.text.wanted_symbol_state_bytes,"ax",@progbits
	.section	.text.wanted_symbols_bytes,"ax",@progbits
	.global	wanted_symbols_bytes
	.p2align	2
	.type	wanted_symbols_bytes,@function
wanted_symbols_bytes:
	entry	a1, 32
	l32r	a2, .LCPI12_0
	retw.n
.Lfunc_end12:
	.size	wanted_symbols_bytes, .Lfunc_end12-wanted_symbols_bytes

	.literal_position
	.literal .LCPI13_0, 65535
	.literal .LCPI13_1, 65920
	.literal .LCPI13_2, 65924
	.literal .LCPI13_3, .Lanon.260888f27f1a08777b466ad23a17c2a5.26
	.literal .LCPI13_4, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI13_5, 58372
	.literal .LCPI13_6, 58368
	.literal .LCPI13_7, 58424
	.literal .LCPI13_8, memset
	.literal .LCPI13_9, 58710
	.literal .LCPI13_10, 58708
	.literal .LCPI13_11, 58704
	.literal .LCPI13_12, 58700
	.literal .LCPI13_13, 58696
	.literal .LCPI13_14, 58692
	.section	.text.wanted_symbols_bytes,"ax",@progbits
	.section	.text.wanted_symbols_cancel,"ax",@progbits
	.global	wanted_symbols_cancel
	.p2align	2
	.type	wanted_symbols_cancel,@function
wanted_symbols_cancel:
	entry	a1, 32
	mov.n	a8, a2
	l32r	a9, .LCPI13_0
	and	a9, a3, a9
	movi.n	a2, 0
	beqz	a9, .LBB13_7
	addi.n	a9, a3, -1
	l32r	a10, .LCPI13_0
	and	a10, a9, a10
	movi	a11, 767
	bgeu	a11, a10, .LBB13_2
	j	.LBB13_7
.LBB13_2:
	l32r	a10, .LCPI13_0
	and	a9, a9, a10
	movi.n	a10, 48
	mull	a9, a9, a10
	add.n	a9, a8, a9
	l32i.n	a10, a9, 4
	l32i.n	a9, a9, 0
	and	a9, a9, a10
	beqi	a9, -1, .LBB13_7
	l32r	a9, .LCPI13_1
	add.n	a6, a8, a9
	l32i.n	a10, a6, 0
	beqi	a10, 16, .LBB13_7
	mov.n	a5, a3
	l32r	a9, .LCPI13_2
	add.n	a9, a8, a9
	l32i.n	a3, a9, 0
	beqi	a3, -1, .LBB13_7
	addi.n	a11, a3, 1
	s32i.n	a11, a9, 0
	movi.n	a9, 15
	bltu	a9, a10, .LBB13_8
	movi	a9, 344
	mull	a9, a10, a9
	add.n	a4, a8, a9
	l32r	a8, .LCPI13_5
	add.n	a8, a4, a8
	movi.n	a7, 0
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI13_6
	add.n	a8, a4, a8
	movi.n	a9, 5
	s32i.n	a9, a8, 0
	l32r	a8, .LCPI13_7
	add.n	a10, a4, a8
	movi	a12, 260
	l32r	a8, .LCPI13_8
	mov.n	a11, a7
	callx8	a8
	l32r	a8, .LCPI13_9
	add.n	a8, a4, a8
	movi.n	a2, 1
	s16i	a2, a8, 0
	l32r	a8, .LCPI13_10
	add.n	a8, a4, a8
	s16i	a5, a8, 0
	l32r	a8, .LCPI13_11
	add.n	a8, a4, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI13_12
	add.n	a8, a4, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI13_13
	add.n	a8, a4, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI13_14
	add.n	a8, a4, a8
	s32i.n	a3, a8, 0
	l32i.n	a8, a6, 0
	addi.n	a8, a8, 1
	s32i.n	a8, a6, 0
	retw.n
.LBB13_7:
	retw.n
.LBB13_8:
	movi.n	a11, 16
	l32r	a12, .LCPI13_3
	l32r	a8, .LCPI13_4
	callx8	a8
.Lfunc_end13:
	.size	wanted_symbols_cancel, .Lfunc_end13-wanted_symbols_cancel

	.literal_position
	.literal .LCPI14_0, 36864
	.literal .LCPI14_1, 58036
	.literal .LCPI14_2, 58032
	.literal .LCPI14_3, 57700
	.literal .LCPI14_4, 57696
	.literal .LCPI14_5, 57364
	.literal .LCPI14_6, 57360
	.literal .LCPI14_7, 57028
	.literal .LCPI14_8, 57024
	.literal .LCPI14_9, 56692
	.literal .LCPI14_10, 56688
	.literal .LCPI14_11, 56356
	.literal .LCPI14_12, 56352
	.literal .LCPI14_13, 56020
	.literal .LCPI14_14, 56016
	.literal .LCPI14_15, 55684
	.literal .LCPI14_16, 55680
	.literal .LCPI14_17, 55348
	.literal .LCPI14_18, 55344
	.literal .LCPI14_19, 55012
	.literal .LCPI14_20, 55008
	.literal .LCPI14_21, 54676
	.literal .LCPI14_22, 54672
	.literal .LCPI14_23, 54340
	.literal .LCPI14_24, 54336
	.literal .LCPI14_25, 54004
	.literal .LCPI14_26, 54000
	.literal .LCPI14_27, 53668
	.literal .LCPI14_28, 53664
	.literal .LCPI14_29, 53332
	.literal .LCPI14_30, 53328
	.literal .LCPI14_31, 52996
	.literal .LCPI14_32, 52992
	.literal .LCPI14_33, 52660
	.literal .LCPI14_34, 52656
	.literal .LCPI14_35, 52324
	.literal .LCPI14_36, 52320
	.literal .LCPI14_37, 51988
	.literal .LCPI14_38, 51984
	.literal .LCPI14_39, 51652
	.literal .LCPI14_40, 51648
	.literal .LCPI14_41, 51316
	.literal .LCPI14_42, 51312
	.literal .LCPI14_43, 50980
	.literal .LCPI14_44, 50976
	.literal .LCPI14_45, 50644
	.literal .LCPI14_46, 50640
	.literal .LCPI14_47, 50308
	.literal .LCPI14_48, 50304
	.literal .LCPI14_49, 49972
	.literal .LCPI14_50, 49968
	.literal .LCPI14_51, 49636
	.literal .LCPI14_52, 49632
	.literal .LCPI14_53, 49300
	.literal .LCPI14_54, 49296
	.literal .LCPI14_55, 48964
	.literal .LCPI14_56, 48960
	.literal .LCPI14_57, 48628
	.literal .LCPI14_58, 48624
	.literal .LCPI14_59, 48292
	.literal .LCPI14_60, 48288
	.literal .LCPI14_61, 47956
	.literal .LCPI14_62, 47952
	.literal .LCPI14_63, 47620
	.literal .LCPI14_64, 47616
	.literal .LCPI14_65, 47284
	.literal .LCPI14_66, 47280
	.literal .LCPI14_67, 46948
	.literal .LCPI14_68, 46944
	.literal .LCPI14_69, 46612
	.literal .LCPI14_70, 46608
	.literal .LCPI14_71, 46276
	.literal .LCPI14_72, 46272
	.literal .LCPI14_73, 45940
	.literal .LCPI14_74, 45936
	.literal .LCPI14_75, 45604
	.literal .LCPI14_76, 45600
	.literal .LCPI14_77, 45268
	.literal .LCPI14_78, 45264
	.literal .LCPI14_79, 44932
	.literal .LCPI14_80, 44928
	.literal .LCPI14_81, 44596
	.literal .LCPI14_82, 44592
	.literal .LCPI14_83, 44260
	.literal .LCPI14_84, 44256
	.literal .LCPI14_85, 43924
	.literal .LCPI14_86, 43920
	.literal .LCPI14_87, 43588
	.literal .LCPI14_88, 43584
	.literal .LCPI14_89, 43252
	.literal .LCPI14_90, 43248
	.literal .LCPI14_91, 42916
	.literal .LCPI14_92, 42912
	.literal .LCPI14_93, 42580
	.literal .LCPI14_94, 42576
	.literal .LCPI14_95, 42244
	.literal .LCPI14_96, 42240
	.literal .LCPI14_97, 41908
	.literal .LCPI14_98, 41904
	.literal .LCPI14_99, 41572
	.literal .LCPI14_100, 41568
	.literal .LCPI14_101, 41236
	.literal .LCPI14_102, 41232
	.literal .LCPI14_103, 40900
	.literal .LCPI14_104, 40896
	.literal .LCPI14_105, 40564
	.literal .LCPI14_106, 40560
	.literal .LCPI14_107, 40228
	.literal .LCPI14_108, 40224
	.literal .LCPI14_109, 39892
	.literal .LCPI14_110, 39888
	.literal .LCPI14_111, 39556
	.literal .LCPI14_112, 39552
	.literal .LCPI14_113, 39220
	.literal .LCPI14_114, 39216
	.literal .LCPI14_115, 38884
	.literal .LCPI14_116, 38880
	.literal .LCPI14_117, 38548
	.literal .LCPI14_118, 38544
	.literal .LCPI14_119, 38212
	.literal .LCPI14_120, 38208
	.literal .LCPI14_121, 37876
	.literal .LCPI14_122, 37872
	.literal .LCPI14_123, 37540
	.literal .LCPI14_124, 37536
	.literal .LCPI14_125, 37204
	.literal .LCPI14_126, 37200
	.literal .LCPI14_127, 36868
	.literal .LCPI14_128, 63872
	.literal .LCPI14_129, 2048
	.literal .LCPI14_130, 63532
	.literal .LCPI14_131, 63528
	.literal .LCPI14_132, 63188
	.literal .LCPI14_133, 63184
	.literal .LCPI14_134, 62844
	.literal .LCPI14_135, 62840
	.literal .LCPI14_136, 62500
	.literal .LCPI14_137, 62496
	.literal .LCPI14_138, 62156
	.literal .LCPI14_139, 62152
	.literal .LCPI14_140, 61812
	.literal .LCPI14_141, 61808
	.literal .LCPI14_142, 61468
	.literal .LCPI14_143, 61464
	.literal .LCPI14_144, 61124
	.literal .LCPI14_145, 61120
	.literal .LCPI14_146, 60780
	.literal .LCPI14_147, 60776
	.literal .LCPI14_148, 60436
	.literal .LCPI14_149, 60432
	.literal .LCPI14_150, 60092
	.literal .LCPI14_151, 60088
	.literal .LCPI14_152, 59748
	.literal .LCPI14_153, 59744
	.literal .LCPI14_154, 59404
	.literal .LCPI14_155, 59400
	.literal .LCPI14_156, 59060
	.literal .LCPI14_157, 59056
	.literal .LCPI14_158, 58716
	.literal .LCPI14_159, 58712
	.literal .LCPI14_160, 58372
	.literal .LCPI14_161, 58368
	.literal .LCPI14_162, 65932
	.literal .LCPI14_163, 65928
	.literal .LCPI14_164, 65924
	.literal .LCPI14_165, 65920
	.section	.text.wanted_symbols_cancel,"ax",@progbits
	.section	.text.wanted_symbols_init,"ax",@progbits
	.global	wanted_symbols_init
	.p2align	2
	.type	wanted_symbols_init,@function
wanted_symbols_init:
	entry	a1, 32
	movi.n	a9, 0
	movi.n	a8, -1
.LBB14_1:
	add.n	a10, a2, a9
	s32i.n	a8, a10, 4
	s32i.n	a8, a10, 0
	addi	a9, a9, 48
	l32r	a10, .LCPI14_0
	bne	a9, a10, .LBB14_1
	l32r	a9, .LCPI14_1
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_2
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_3
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_4
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_5
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_6
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_7
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_8
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_9
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_10
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_11
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_12
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_13
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_14
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_15
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_16
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_17
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_18
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_19
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_20
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_21
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_22
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_23
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_24
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_25
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_26
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_27
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_28
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_29
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_30
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_31
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_32
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_33
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_34
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_35
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_36
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_37
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_38
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_39
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_40
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_41
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_42
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_43
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_44
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_45
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_46
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_47
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_48
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_49
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_50
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_51
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_52
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_53
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_54
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_55
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_56
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_57
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_58
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_59
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_60
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_61
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_62
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_63
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_64
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_65
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_66
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_67
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_68
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_69
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_70
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_71
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_72
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_73
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_74
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_75
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_76
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_77
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_78
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_79
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_80
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_81
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_82
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_83
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_84
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_85
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_86
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_87
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_88
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_89
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_90
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_91
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_92
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_93
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_94
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_95
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_96
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_97
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_98
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_99
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_100
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_101
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_102
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_103
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_104
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_105
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_106
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_107
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_108
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_109
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_110
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_111
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_112
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_113
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_114
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_115
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_116
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_117
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_118
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_119
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_120
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_121
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_122
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_123
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_124
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_125
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_126
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_127
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_0
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_128
	add.n	a9, a2, a9
	movi.n	a10, 0
.LBB14_3:
	add.n	a11, a9, a10
	s32i.n	a8, a11, 0
	addi	a10, a10, 16
	l32r	a11, .LCPI14_129
	bne	a10, a11, .LBB14_3
	l32r	a9, .LCPI14_130
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_131
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_132
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_133
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_134
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_135
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_136
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_137
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_138
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_139
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_140
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_141
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_142
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_143
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_144
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_145
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_146
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_147
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_148
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_149
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_150
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_151
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_152
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_153
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_154
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_155
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_156
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_157
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_158
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_159
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_160
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_161
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a8, .LCPI14_162
	add.n	a9, a2, a8
	movi.n	a8, 1
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_163
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_164
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI14_165
	add.n	a9, a2, a9
	movi.n	a10, 0
	s32i.n	a10, a9, 0
	mov.n	a2, a8
	retw.n
.Lfunc_end14:
	.size	wanted_symbols_init, .Lfunc_end14-wanted_symbols_init

	.literal_position
	.literal .LCPI15_0, 65920
	.literal .LCPI15_1, .Lanon.260888f27f1a08777b466ad23a17c2a5.25
	.literal .LCPI15_2, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI15_3, 58368
	.literal .LCPI15_4, 63872
	.literal .LCPI15_5, 65924
	.literal .LCPI15_6, memcpy
	.literal .LCPI15_7, 65535
	.literal .LCPI15_8, 36868
	.literal .LCPI15_9, 36864
	.literal .LCPI15_10, 37176
	.literal .LCPI15_11, 21504
	.literal .LCPI15_12, 37184
	.literal .LCPI15_13, 37120
	.literal .LCPI15_14, .Lanon.260888f27f1a08777b466ad23a17c2a5.1
	.literal .LCPI15_15, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI15_16, 36976
	.literal .LCPI15_17, 36984
	.literal .LCPI15_18, 36936
	.literal .LCPI15_19, 36932
	.literal .LCPI15_20, 36988
	.literal .LCPI15_21, 36980
	.literal .LCPI15_22, 36964
	.literal .LCPI15_23, 36960
	.literal .LCPI15_24, 36928
	.literal .LCPI15_25, 36896
	.literal .LCPI15_26, 36900
	.literal .LCPI15_27, _RINvMNtCsjJ35ykBksse_12wanted_round14tile_animationNtB3_8Animator4playNtCshBJVZGvD1wE_25wanted_symbol_owner_check7SurfaceEB18_
	.literal .LCPI15_28, memcpy
	.literal .LCPI15_29, .Lanon.260888f27f1a08777b466ad23a17c2a5.20
	.literal .LCPI15_30, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI15_31, 36940
	.literal .LCPI15_32, 37132
	.literal .LCPI15_33, 37128
	.literal .LCPI15_34, 37164
	.literal .LCPI15_35, 37137
	.literal .LCPI15_36, 37160
	.literal .LCPI15_37, 37136
	.literal .LCPI15_38, .Lanon.260888f27f1a08777b466ad23a17c2a5.19
	.literal .LCPI15_39, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI15_40, 37188
	.literal .LCPI15_41, memcpy
	.literal .LCPI15_42, memset
	.literal .LCPI15_43, .Lanon.260888f27f1a08777b466ad23a17c2a5.2
	.literal .LCPI15_44, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI15_45, .Lanon.260888f27f1a08777b466ad23a17c2a5.18
	.literal .LCPI15_46, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI15_47, 63882
	.literal .LCPI15_48, 63880
	.literal .LCPI15_49, 2048
	.literal .LCPI15_50, memcpy
	.literal .LCPI15_51, memcpy
	.literal .LCPI15_52, 63884
	.literal .LCPI15_53, 63876
	.literal .LCPI15_54, 37192
	.literal .LCPI15_55, 37190
	.literal .LCPI15_56, __eqdf2
	.literal .LCPI15_57, 131072
	.literal .LCPI15_58, 262145
	.literal .LCPI15_59, __eqdf2
	.literal .LCPI15_60, memcpy
	.literal .LCPI15_61, .Lanon.260888f27f1a08777b466ad23a17c2a5.17
	.literal .LCPI15_62, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI15_63, memcpy
	.literal .LCPI15_64, memcpy
	.literal .LCPI15_65, .Lanon.260888f27f1a08777b466ad23a17c2a5.13
	.literal .LCPI15_66, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI15_67, 37124
	.literal .LCPI15_68, 36948
	.literal .LCPI15_69, 2146435072
	.literal .LCPI15_70, 36944
	.literal .LCPI15_71, 36920
	.literal .LCPI15_72, 36924
	.literal .LCPI15_73, 36872
	.literal .LCPI15_74, 36876
	.literal .LCPI15_75, 36880
	.literal .LCPI15_76, 36888
	.literal .LCPI15_77, 36884
	.literal .LCPI15_78, 36892
	.literal .LCPI15_79, 36904
	.literal .LCPI15_80, 36972
	.literal .LCPI15_81, .Lanon.260888f27f1a08777b466ad23a17c2a5.3
	.literal .LCPI15_82, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI15_83, 37004
	.literal .LCPI15_84, 37000
	.literal .LCPI15_85, 36992
	.literal .LCPI15_86, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI15_87, 36908
	.literal .LCPI15_88, 2147483647
	.literal .LCPI15_89, 1048575
	.literal .LCPI15_90, -1048576
	.literal .LCPI15_91, 2145386496
	.literal .LCPI15_92, __subdf3
	.literal .LCPI15_93, 36952
	.literal .LCPI15_94, 36956
	.literal .LCPI15_95, __divdf3
	.literal .LCPI15_96, 1072693248
	.literal .LCPI15_97, __subdf3
	.literal .LCPI15_98, __gedf2
	.literal .LCPI15_99, __subdf3
	.literal .LCPI15_100, __floatsidf
	.literal .LCPI15_101, __muldf3
	.literal .LCPI15_102, __floatsidf
	.literal .LCPI15_103, __muldf3
	.literal .LCPI15_104, __adddf3
	.literal .LCPI15_105, -1042284544
	.literal .LCPI15_106, __gedf2
	.literal .LCPI15_107, __fixdfsi
	.literal .LCPI15_108, -2147483648
	.literal .LCPI15_109, -4194304
	.literal .LCPI15_110, 1105199103
	.literal .LCPI15_111, __gtdf2
	.literal .LCPI15_112, __unorddf2
	.literal .LCPI15_113, __gedf2
	.literal .LCPI15_114, 36968
	.literal .LCPI15_115, _RINvMNtCsjJ35ykBksse_12wanted_round14tile_animationNtB3_8Animator12reset_fieldsNtCshBJVZGvD1wE_25wanted_symbol_owner_check7SurfaceEB1h_
	.literal .LCPI15_116, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI15_117, memcpy
	.literal .LCPI15_118, .Lanon.260888f27f1a08777b466ad23a17c2a5.15
	.literal .LCPI15_119, .Lanon.260888f27f1a08777b466ad23a17c2a5.16
	.literal .LCPI15_120, _RNvNtCsl0oeNk2RCTH_4core9panicking5panic
	.literal .LCPI15_121, .Lanon.260888f27f1a08777b466ad23a17c2a5.14
	.literal .LCPI15_122, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI15_123, __subdf3
	.literal .LCPI15_124, __ledf2
	.literal .LCPI15_125, _RINvMs2_NtCsjJ35ykBksse_12wanted_round16symbol_animationINtB6_7SymbolsKj300_Kj40_Kj80_Kj10_E9play_tileNtCshBJVZGvD1wE_25wanted_symbol_owner_check6LayoutEB1E_
	.literal .LCPI15_126, .Lanon.260888f27f1a08777b466ad23a17c2a5.12
	.literal .LCPI15_127, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI15_128, memset
	.literal .LCPI15_129, 58032
	.literal .LCPI15_130, .Lanon.260888f27f1a08777b466ad23a17c2a5.28
	.literal .LCPI15_131, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI15_132, .Lanon.260888f27f1a08777b466ad23a17c2a5.27
	.literal .LCPI15_133, _RNvNtNtCsl0oeNk2RCTH_4core5slice5index16slice_index_fail
	.literal .LCPI15_134, _RINvNtNtNtCsl0oeNk2RCTH_4core5slice4sort8unstable7ipnsortNtNtCsjJ35ykBksse_12wanted_round16symbol_animation6HandleNCINvMB6_SBT_20sort_unstable_by_keymNCNvMs2_BV_INtBV_7SymbolsKj300_Kj40_Kj80_Kj10_E6mappeds_0E0ECshBJVZGvD1wE_25wanted_symbol_owner_check
	.literal .LCPI15_135, _RINvNtNtNtNtCsl0oeNk2RCTH_4core5slice4sort6shared9smallsort25insertion_sort_shift_leftNtNtCsjJ35ykBksse_12wanted_round16symbol_animation6HandleNCINvMB8_SB1m_20sort_unstable_by_keymNCNvMs2_B1o_INtB1o_7SymbolsKj300_Kj40_Kj80_Kj10_E6mappeds_0E0ECshBJVZGvD1wE_25wanted_symbol_owner_check
	.literal .LCPI15_136, memcpy
	.literal .LCPI15_137, memcpy
	.literal .LCPI15_138, .Lanon.260888f27f1a08777b466ad23a17c2a5.11
	.literal .LCPI15_139, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI15_140, memcpy
	.literal .LCPI15_141, _RNvMs2_NtCsjJ35ykBksse_12wanted_round16symbol_animationINtB5_7SymbolsKj300_Kj40_Kj80_Kj10_E4clipCshBJVZGvD1wE_25wanted_symbol_owner_check
	.literal .LCPI15_142, __floatunsidf
	.literal .LCPI15_143, __divdf3
	.literal .LCPI15_144, __gtdf2
	.literal .LCPI15_145, _RINvMs2_NtCsjJ35ykBksse_12wanted_round16symbol_animationINtB6_7SymbolsKj300_Kj40_Kj80_Kj10_E9play_tileNtCshBJVZGvD1wE_25wanted_symbol_owner_check6LayoutEB1E_
	.literal .LCPI15_146, .Lanon.260888f27f1a08777b466ad23a17c2a5.10
	.literal .LCPI15_147, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI15_148, .Lanon.260888f27f1a08777b466ad23a17c2a5.9
	.literal .LCPI15_149, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI15_150, .Lanon.260888f27f1a08777b466ad23a17c2a5.8
	.literal .LCPI15_151, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI15_152, memcpy
	.literal .LCPI15_153, .Lanon.260888f27f1a08777b466ad23a17c2a5.5
	.literal .LCPI15_154, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI15_155, .Lanon.260888f27f1a08777b466ad23a17c2a5.7
	.literal .LCPI15_156, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI15_157, .Lanon.260888f27f1a08777b466ad23a17c2a5.6
	.literal .LCPI15_158, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.section	.text.wanted_symbols_init,"ax",@progbits
	.section	.text.wanted_symbols_next,"ax",@progbits
	.global	wanted_symbols_next
	.p2align	2
	.type	wanted_symbols_next,@function
wanted_symbols_next:
	entry	a1, 816
	mov.n	a12, a2
	l32r	a8, .LCPI15_0
	add.n	a13, a12, a8
	l32i.n	a6, a13, 0
	movi.n	a2, 0
	bnez	a6, .LBB15_1
	j	.LBB15_285
.LBB15_1:
	addi.n	a10, a6, -1
	movi.n	a8, 16
	bgeu	a8, a6, .LBB15_2
	j	.LBB15_297
.LBB15_2:
	movi	a14, 344
	mull	a8, a10, a14
	l32r	a9, .LCPI15_3
	add.n	a15, a12, a9
	add.n	a8, a15, a8
	l32i.n	a9, a8, 4
	l32i.n	a11, a8, 0
	and	a9, a11, a9
	bnei	a9, -1, .LBB15_3
	j	.LBB15_285
.LBB15_3:
	l32i	a8, a8, 324
	beq	a8, a5, .LBB15_4
	j	.LBB15_285
.LBB15_4:
	s32i	a2, a1, 116
	l32r	a8, .LCPI15_4
	add.n	a8, a12, a8
	s32i	a8, a1, 96
	l32r	a8, .LCPI15_5
	s32i	a12, a1, 156
	add.n	a8, a12, a8
	s32i	a8, a1, 148
	l32i.n	a9, a3, 4
	movi.n	a8, 12
	s32i	a9, a1, 92
	mull	a8, a9, a8
	s32i	a8, a1, 84
	l32i.n	a8, a3, 8
	s32i	a8, a1, 72
	l32i.n	a8, a3, 12
	s32i	a8, a1, 76
	movi	a8, 168
	add.n	a8, a1, a8
	addi	a8, a8, 0
	addi	a9, a8, 56
	s32i	a9, a1, 108
	addi	a9, a4, 120
	s32i.n	a9, a1, 60
	s32i	a4, a1, 112
	addi	a9, a4, 80
	s32i.n	a9, a1, 56
	l32i.n	a9, a3, 24
	s32i	a9, a1, 64
	l32i.n	a9, a3, 28
	s32i	a9, a1, 68
	l32i.n	a9, a3, 20
	s32i	a9, a1, 104
	l32i.n	a9, a3, 16
	s32i	a9, a1, 100
	addi.n	a9, a8, 8
	s32i	a3, a1, 88
	l32i.n	a8, a3, 0
	addi.n	a8, a8, 4
	s32i	a8, a1, 80
	s32i	a13, a1, 132
	s32i	a14, a1, 140
	s32i	a15, a1, 128
	s32i	a9, a1, 136
.LBB15_5:
	mull	a8, a10, a14
	add.n	a10, a15, a8
	l32i.n	a2, a10, 4
	l32i.n	a7, a10, 0
	and	a8, a7, a2
	bnei	a8, -1, .LBB15_6
	j	.LBB15_288
.LBB15_6:
	s32i	a10, a1, 152
	addi.n	a4, a10, 8
	movi	a5, 336
	l32r	a8, .LCPI15_6
	mov.n	a10, a9
	mov.n	a11, a4
	mov.n	a12, a5
	callx8	a8
	l16ui	a8, a1, 508
	bnez	a8, .LBB15_7
	j	.LBB15_287
.LBB15_7:
	addi.n	a15, a8, -1
	l32r	a8, .LCPI15_7
	and	a8, a15, a8
	movi	a9, 767
	bgeu	a9, a8, .LBB15_8
	j	.LBB15_287
.LBB15_8:
	l32i	a8, a1, 480
	movi.n	a14, 4
	movi	a9, 255
	s32i	a9, a1, 164
	beqz	a8, .LBB15_49
	movi.n	a10, 1
	l32i	a9, a1, 152
	l32i	a8, a9, 312
	and	a8, a8, a10
	beqz	a8, .LBB15_48
	bnei	a6, 16, .LBB15_11
	j	.LBB15_287
.LBB15_11:
	l32i	a8, a1, 148
	l32i.n	a8, a8, 0
	bnei	a8, -1, .LBB15_12
	j	.LBB15_287
.LBB15_12:
	s32i	a10, a1, 120
	s32i	a4, a1, 124
	movi.n	a3, 2
	l32i	a4, a9, 324
	l32i	a11, a9, 320
	l32i	a7, a9, 316
	movi.n	a10, 0
	l32i	a9, a1, 156
	j	.LBB15_14
.LBB15_13:
	add.n	a10, a10, a5
	l32r	a8, .LCPI15_11
	bne	a10, a8, .LBB15_14
	j	.LBB15_286
.LBB15_14:
	add.n	a8, a9, a10
	l32r	a12, .LCPI15_8
	add.n	a12, a8, a12
	l32i.n	a12, a12, 0
	l32r	a13, .LCPI15_9
	add.n	a13, a8, a13
	l32i.n	a13, a13, 0
	and	a12, a13, a12
	beqi	a12, -1, .LBB15_13
	l32r	a12, .LCPI15_10
	add.n	a12, a8, a12
	l32i.n	a12, a12, 0
	bne	a12, a7, .LBB15_13
	s32i.n	a4, a1, 52
	l32r	a12, .LCPI15_8
	add.n	a12, a8, a12
	l32i.n	a12, a12, 0
	l32r	a13, .LCPI15_9
	add.n	a13, a8, a13
	l32i.n	a13, a13, 0
	and	a12, a13, a12
	bnei	a12, -1, .LBB15_17
	j	.LBB15_290
.LBB15_17:
	l32r	a12, .LCPI15_12
	add.n	a12, a8, a12
	l32i.n	a12, a12, 0
	addi.n	a13, a12, -1
	movi.n	a2, 0
	bltui	a13, 2, .LBB15_18
	j	.LBB15_285
.LBB15_18:
	l32r	a12, .LCPI15_13
	add.n	a12, a8, a12
	l32i.n	a12, a12, 0
	bnez	a12, .LBB15_19
	j	.LBB15_285
.LBB15_19:
	s32i.n	a13, a1, 44
	s32i.n	a15, a1, 48
	movi.n	a13, 8
	bgeu	a13, a12, .LBB15_20
	j	.LBB15_302
.LBB15_20:
	_slli	a13, a12, 4
	add.n	a12, a9, a13
	add.n	a12, a12, a10
	l32r	a10, .LCPI15_16
	add.n	a10, a12, a10
	l32i.n	a15, a10, 0
	bnei	a15, -1, .LBB15_21
	j	.LBB15_285
.LBB15_21:
	l32r	a10, .LCPI15_17
	add.n	a10, a12, a10
	l32i.n	a10, a10, 0
	beq	a10, a11, .LBB15_22
	j	.LBB15_285
.LBB15_22:
	s32i	a14, a1, 160
	l32r	a10, .LCPI15_18
	add.n	a10, a8, a10
	l32i.n	a14, a10, 0
	l32r	a10, .LCPI15_19
	add.n	a10, a8, a10
	l32i.n	a9, a10, 0
	s32i	a9, a1, 144
	add.n	a13, a8, a13
	l32r	a10, .LCPI15_20
	add.n	a10, a13, a10
	l8ui	a10, a10, 0
	l32r	a11, .LCPI15_21
	add.n	a11, a13, a11
	l32i.n	a11, a11, 0
	j	.LBB15_25
.LBB15_23:
	mov.n	a10, a3
.LBB15_24:
	l32r	a9, .LCPI15_16
	add.n	a9, a12, a9
	l32i.n	a15, a9, 0
	bnei	a15, -1, .LBB15_25
	j	.LBB15_289
.LBB15_25:
	l32i	a9, a1, 164
	and	a10, a10, a9
	beqz	a10, .LBB15_29
	beqi	a10, 1, .LBB15_27
	j	.LBB15_38
.LBB15_27:
	l32r	a9, .LCPI15_20
	add.n	a9, a13, a9
	s8i	a3, a9, 0
	bnei	a15, 2, .LBB15_23
	l32r	a9, .LCPI15_31
	add.n	a9, a8, a9
	l32i.n	a4, a9, 0
	l32r	a9, .LCPI15_18
	add.n	a9, a8, a9
	movi.n	a15, -1
	s32i.n	a15, a9, 0
	movi.n	a9, 1
	and	a9, a14, a9
	mov.n	a10, a3
	mov.n	a14, a15
	bnez	a9, .LBB15_24
	j	.LBB15_33
.LBB15_29:
	l32r	a10, .LCPI15_20
	add.n	a4, a13, a10
	movi.n	a10, 1
	s8i	a10, a4, 0
	l32i	a9, a1, 160
	bltu	a9, a15, .LBB15_32
	ssl	a15
	sll	a4, a10
	movi.n	a9, 19
	and	a9, a4, a9
	mov.n	a4, a11
	beqz	a9, .LBB15_32
.LBB15_31:
	and	a9, a15, a10
	bnez	a9, .LBB15_24
	j	.LBB15_33
.LBB15_32:
	l32r	a9, .LCPI15_24
	add.n	a9, a8, a9
	l32i.n	a15, a9, 0
	movi.n	a4, -1
	s32i.n	a4, a9, 0
	l32i	a4, a1, 144
	bnei	a15, -1, .LBB15_31
	j	.LBB15_24
.LBB15_33:
	l32r	a9, .LCPI15_32
	add.n	a9, a8, a9
	l32i.n	a9, a9, 0
	l32r	a10, .LCPI15_33
	add.n	a10, a8, a10
	l32i.n	a10, a10, 0
	and	a11, a10, a9
	bnei	a11, -1, .LBB15_34
	j	.LBB15_285
.LBB15_34:
	l32r	a11, .LCPI15_36
	add.n	a11, a8, a11
	l32i.n	a11, a11, 0
	beq	a11, a4, .LBB15_35
	j	.LBB15_285
.LBB15_35:
	bltui	a6, 16, .LBB15_36
	j	.LBB15_305
.LBB15_36:
	l32r	a11, .LCPI15_34
	add.n	a2, a8, a11
	l32r	a11, .LCPI15_35
	add.n	a11, a8, a11
	l32r	a12, .LCPI15_37
	add.n	a12, a8, a12
	l8ui	a12, a12, 0
	l32r	a13, .LCPI15_40
	add.n	a8, a8, a13
	l16ui	a8, a8, 0
	s32i	a8, a1, 164
	l32i	a8, a1, 140
	mull	a8, a6, a8
	l32i	a3, a1, 128
	add.n	a5, a3, a8
	s32i.n	a9, a5, 4
	s32i.n	a10, a5, 0
	s8i	a12, a5, 8
	addi.n	a10, a5, 9
	movi.n	a12, 23
	l32r	a8, .LCPI15_41
	callx8	a8
	s32i.n	a4, a5, 32
	l32i.n	a8, a2, 8
	l32i.n	a9, a2, 4
	l32i.n	a10, a2, 0
	s32i.n	a7, a5, 48
	s32i.n	a10, a5, 36
	s32i.n	a9, a5, 40
	s32i.n	a8, a5, 44
	addi	a10, a5, 56
	movi.n	a6, 0
	movi	a12, 260
	l32r	a8, .LCPI15_42
	mov.n	a11, a6
	callx8	a8
	s16i	a6, a5, 342
	l32i	a8, a1, 164
	s16i	a8, a5, 340
	s32i	a6, a5, 336
	s32i	a6, a5, 332
	s32i	a6, a5, 328
	l32i.n	a8, a1, 52
	s32i	a8, a5, 324
	l32i	a13, a1, 132
	l32i.n	a10, a13, 0
	addi.n	a6, a10, 1
	s32i.n	a6, a13, 0
	bltui	a10, 16, .LBB15_37
	j	.LBB15_304
.LBB15_37:
	l32i	a14, a1, 140
	mull	a8, a10, a14
	add.n	a10, a3, a8
	l32i.n	a2, a10, 4
	l32i.n	a7, a10, 0
	and	a8, a7, a2
	l32i	a9, a1, 136
	beqi	a8, -1, .LBB15_312
	j	.LBB15_6
.LBB15_312:
	j	.LBB15_288
.LBB15_38:
	beqi	a10, 2, .LBB15_39
	j	.LBB15_285
.LBB15_39:
	l32r	a9, .LCPI15_16
	add.n	a9, a13, a9
	movi.n	a10, -1
	s32i.n	a10, a9, 0
	l32r	a9, .LCPI15_13
	add.n	a9, a8, a9
	l32i.n	a10, a9, 0
	addi.n	a10, a10, -1
	s32i.n	a10, a9, 0
	l32i	a14, a1, 160
	l32i	a4, a1, 124
	beqi	a15, 3, .LBB15_40
	j	.LBB15_46
.LBB15_40:
	l32r	a9, .LCPI15_22
	add.n	a9, a8, a9
	l32i.n	a11, a9, 0
	l32r	a9, .LCPI15_23
	add.n	a9, a8, a9
	l32i.n	a12, a9, 0
	and	a9, a12, a11
	bnei	a9, -1, .LBB15_41
	j	.LBB15_285
.LBB15_41:
	l32r	a10, .LCPI15_9
	l32r	a9, .LCPI15_23
	add.n	a9, a8, a9
	addi.n	a13, a12, 1
	s32i.n	a13, a9, 0
	movi.n	a12, 0
	l32i	a9, a1, 120
	beq	a13, a12, .LBB15_43
	mov.n	a9, a12
.LBB15_43:
	add.n	a9, a11, a9
	l32r	a11, .LCPI15_22
	add.n	a11, a8, a11
	s32i.n	a9, a11, 0
	l32r	a9, .LCPI15_24
	add.n	a9, a8, a9
	l32i.n	a9, a9, 0
	bnei	a9, -1, .LBB15_46
	l32r	a9, .LCPI15_25
	add.n	a9, a8, a9
	l32i.n	a9, a9, 0
	movi.n	a2, 0
	beqi	a9, 1, .LBB15_45
	j	.LBB15_285
.LBB15_45:
	add.n	a10, a8, a10
	movi.n	a9, 40
	l32i.n	a11, a1, 44
	mull	a9, a11, a9
	l32i	a11, a1, 112
	add.n	a9, a11, a9
	l32r	a11, .LCPI15_26
	add.n	a8, a8, a11
	l32i.n	a13, a8, 0
	s32i.n	a9, a1, 0
	movi.n	a14, 1
	l32r	a8, .LCPI15_27
	l32i	a11, a1, 100
	l32i	a12, a1, 104
	callx8	a8
	l32i	a14, a1, 160
	l32i	a9, a1, 164
	and	a8, a10, a9
	beq	a8, a9, .LBB15_46
	j	.LBB15_285
.LBB15_46:
	l32i	a9, a1, 152
	l32i.n	a2, a9, 4
	l32i.n	a7, a9, 0
	and	a8, a7, a2
	bnei	a8, -1, .LBB15_47
	j	.LBB15_291
.LBB15_47:
	movi.n	a8, 0
	s32i	a8, a9, 312
	l32i.n	a15, a1, 48
.LBB15_48:
	movi	a12, 336
	l32r	a8, .LCPI15_28
	l32i	a10, a1, 136
	mov.n	a11, a4
	mov.n	a6, a14
	mov.n	a4, a15
	callx8	a8
	mov.n	a15, a4
	mov.n	a14, a6
.LBB15_49:
	s32i	a7, a1, 168
	movi.n	a8, 0
	movi.n	a10, 1
	mov.n	a9, a10
	l32i	a13, a1, 156
	bltu	a10, a7, .LBB15_59
	mov.n	a9, a8
	s32i	a2, a1, 172
	beq	a2, a8, .LBB15_60
.LBB15_51:
	beq	a2, a8, .LBB15_61
.LBB15_52:
	mov.n	a9, a10
	beq	a9, a8, .LBB15_62
.LBB15_53:
	addi	a14, a7, -2
	addi.n	a9, a14, -1
	l32r	a8, .LCPI15_7
	and	a8, a15, a8
	bltui	a9, 3, .LBB15_63
.LBB15_54:
	movi	a6, 343
	bnez	a14, .LBB15_71
	movi	a9, 168
	add.n	a9, a1, a9
	addi	a9, a9, 0
	add.n	a9, a9, a6
	l8ui	a9, a9, 0
	beqz	a9, .LBB15_56
	j	.LBB15_175
.LBB15_56:
	movi.n	a9, 48
	mull	a8, a8, a9
	add.n	a7, a13, a8
	l32i.n	a8, a7, 4
	l32i.n	a9, a7, 0
	and	a8, a9, a8
	bnei	a8, -1, .LBB15_57
	j	.LBB15_295
.LBB15_57:
	l16ui	a8, a7, 40
	movi.n	a5, 1
	and	a8, a8, a5
	movi.n	a2, 0
	beq	a8, a2, .LBB15_58
	j	.LBB15_144
.LBB15_58:
	l16ui	a3, a1, 192
	j	.LBB15_145
.LBB15_59:
	s32i	a2, a1, 172
	bne	a2, a8, .LBB15_51
.LBB15_60:
	mov.n	a10, a8
	bne	a2, a8, .LBB15_52
.LBB15_61:
	bne	a9, a8, .LBB15_53
.LBB15_62:
	addi.n	a9, a14, -1
	l32r	a8, .LCPI15_7
	and	a8, a15, a8
	bgeui	a9, 3, .LBB15_54
.LBB15_63:
	movi	a4, 343
	movi	a9, 168
	add.n	a9, a1, a9
	addi	a9, a9, 0
	add.n	a9, a9, a4
	l8ui	a9, a9, 0
	beqz	a9, .LBB15_100
	bnei	a9, 1, .LBB15_65
	j	.LBB15_80
.LBB15_65:
	beqi	a9, 2, .LBB15_66
	j	.LBB15_191
.LBB15_66:
	bnei	a14, 2, .LBB15_67
	j	.LBB15_108
.LBB15_67:
	beqi	a14, 3, .LBB15_68
	j	.LBB15_175
.LBB15_68:
	l32i	a7, a1, 500
	l32i	a8, a1, 504
	bltu	a7, a8, .LBB15_69
	j	.LBB15_164
.LBB15_69:
	l32i	a8, a1, 112
	l16ui	a5, a8, 176
	addi.n	a6, a7, 1
	s32i	a6, a1, 500
	movi	a8, 168
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi	a12, 344
	l32r	a8, .LCPI15_63
	l32i	a10, a1, 152
	callx8	a8
	movi.n	a8, 0
	bne	a5, a8, .LBB15_70
	j	.LBB15_192
.LBB15_70:
	movi.n	a9, 2
	j	.LBB15_193
.LBB15_71:
	movi	a8, 168
	add.n	a8, a1, a8
	addi	a8, a8, 0
	add.n	a8, a8, a6
	l8ui	a8, a8, 0
	l16ui	a3, a1, 212
	beqz	a8, .LBB15_120
	bnei	a8, 1, .LBB15_73
	j	.LBB15_113
.LBB15_73:
	l32i	a14, a1, 156
	beqi	a8, 2, .LBB15_74
	j	.LBB15_175
.LBB15_74:
	l32i	a2, a1, 196
	l32i	a7, a1, 192
	movi.n	a8, 0
	l16ui	a9, a1, 508
	j	.LBB15_76
.LBB15_75:
	addi	a8, a8, 16
	l32r	a10, .LCPI15_49
	bne	a8, a10, .LBB15_76
	j	.LBB15_143
.LBB15_76:
	add.n	a10, a14, a8
	l32r	a11, .LCPI15_4
	add.n	a11, a10, a11
	l32i.n	a11, a11, 0
	beqi	a11, -1, .LBB15_75
	l32r	a11, .LCPI15_7
	and	a11, a9, a11
	l32r	a12, .LCPI15_48
	add.n	a12, a10, a12
	l16ui	a12, a12, 0
	bne	a12, a11, .LBB15_75
	l32r	a11, .LCPI15_47
	add.n	a11, a10, a11
	l16ui	a11, a11, 0
	l32r	a12, .LCPI15_7
	and	a13, a3, a12
	and	a11, a11, a12
	bne	a11, a13, .LBB15_75
	l32r	a11, .LCPI15_4
	add.n	a10, a10, a11
	movi.n	a11, -1
	s32i.n	a11, a10, 0
	j	.LBB15_75
.LBB15_80:
	l32i	a10, a1, 500
	l32i	a8, a1, 496
	bltu	a10, a8, .LBB15_81
	j	.LBB15_105
.LBB15_81:
	l32i	a8, a1, 132
	l32i.n	a8, a8, 0
	movi.n	a2, 0
	bnei	a8, 16, .LBB15_82
	j	.LBB15_285
.LBB15_82:
	l32i	a8, a1, 148
	l32i.n	a8, a8, 0
	bnei	a8, -1, .LBB15_83
	j	.LBB15_285
.LBB15_83:
	movi.n	a8, 63
	bgeu	a8, a10, .LBB15_84
	j	.LBB15_306
.LBB15_84:
	l32i	a8, a1, 108
	addx4	a8, a10, a8
	l32i.n	a7, a8, 0
	addi.n	a8, a10, 1
	s32i	a8, a1, 500
	movi.n	a6, 0
	j	.LBB15_86
.LBB15_85:
	add.n	a6, a6, a5
	movi.n	a2, 0
	l32r	a8, .LCPI15_11
	bne	a6, a8, .LBB15_86
	j	.LBB15_285
.LBB15_86:
	l32i	a8, a1, 156
	add.n	a4, a8, a6
	l32r	a8, .LCPI15_8
	add.n	a8, a4, a8
	l32i.n	a8, a8, 0
	l32r	a9, .LCPI15_9
	add.n	a9, a4, a9
	l32i.n	a9, a9, 0
	and	a8, a9, a8
	beqi	a8, -1, .LBB15_85
	l32r	a8, .LCPI15_10
	add.n	a8, a4, a8
	l32i.n	a8, a8, 0
	bne	a8, a7, .LBB15_85
	l32r	a8, .LCPI15_8
	add.n	a8, a4, a8
	l32i.n	a8, a8, 0
	l32r	a9, .LCPI15_9
	add.n	a11, a4, a9
	l32i.n	a9, a11, 0
	and	a10, a9, a8
	bnei	a10, -1, .LBB15_89
	j	.LBB15_296
.LBB15_89:
	bnei	a14, 1, .LBB15_90
	j	.LBB15_199
.LBB15_90:
	l32i.n	a15, a1, 40
	bnei	a14, 2, .LBB15_91
	j	.LBB15_196
.LBB15_91:
	beqi	a14, 3, .LBB15_92
	j	.LBB15_300
.LBB15_92:
	l32r	a10, .LCPI15_12
	add.n	a10, a4, a10
	l32i.n	a10, a10, 0
	addi.n	a11, a10, -1
	movi.n	a2, 0
	bltui	a11, 2, .LBB15_93
	j	.LBB15_285
.LBB15_93:
	l32r	a10, .LCPI15_13
	add.n	a10, a4, a10
	l32i.n	a10, a10, 0
	bnei	a10, 8, .LBB15_94
	j	.LBB15_285
.LBB15_94:
	l32r	a12, .LCPI15_67
	add.n	a12, a4, a12
	l32i.n	a12, a12, 0
	mov.n	a15, a12
	bnei	a12, -1, .LBB15_95
	j	.LBB15_285
.LBB15_95:
	l32r	a12, .LCPI15_68
	add.n	a12, a4, a12
	l32r	a13, .LCPI15_69
	s32i.n	a13, a12, 0
	l32r	a12, .LCPI15_70
	add.n	a12, a4, a12
	s32i.n	a2, a12, 0
	l32r	a12, .LCPI15_25
	add.n	a12, a4, a12
	l32i.n	a12, a12, 0
	l32i	a14, a1, 112
	bnei	a12, 1, .LBB15_98
	l32r	a12, .LCPI15_26
	add.n	a12, a4, a12
	l32i.n	a12, a12, 0
	l32i	a13, a1, 104
	bltu	a12, a13, .LBB15_97
	j	.LBB15_285
.LBB15_97:
	movi.n	a13, 56
	mull	a12, a12, a13
	l32i	a13, a1, 100
	add.n	a12, a13, a12
	l8ui	a12, a12, 53
	beqz	a12, .LBB15_98
	j	.LBB15_285
.LBB15_98:
	movi.n	a12, 40
	mull	a11, a11, a12
	add.n	a11, a14, a11
	l32r	a12, .LCPI15_71
	add.n	a12, a4, a12
	l32i.n	a12, a12, 0
	l32r	a13, .LCPI15_72
	add.n	a13, a4, a13
	l32i.n	a13, a13, 0
	s32i.n	a13, a11, 36
	s32i.n	a12, a11, 32
	l32r	a12, .LCPI15_73
	add.n	a12, a4, a12
	l32i.n	a12, a12, 0
	s32i.n	a12, a11, 8
	s32i.n	a9, a11, 0
	l32r	a9, .LCPI15_74
	add.n	a9, a4, a9
	l32i.n	a9, a9, 0
	s32i.n	a9, a11, 12
	s32i.n	a8, a11, 4
	l32r	a8, .LCPI15_75
	add.n	a8, a4, a8
	l32i.n	a8, a8, 0
	l32r	a9, .LCPI15_76
	add.n	a9, a4, a9
	l32i.n	a9, a9, 0
	s32i.n	a9, a11, 24
	s32i.n	a8, a11, 16
	l32r	a8, .LCPI15_77
	add.n	a8, a4, a8
	l32i.n	a8, a8, 0
	l32r	a9, .LCPI15_78
	add.n	a9, a4, a9
	l32i.n	a9, a9, 0
	s32i.n	a9, a11, 28
	s32i.n	a8, a11, 20
	l32r	a8, .LCPI15_25
	add.n	a8, a4, a8
	s32i.n	a2, a8, 0
	l32r	a8, .LCPI15_22
	add.n	a8, a4, a8
	s32i.n	a2, a8, 0
	l32r	a8, .LCPI15_23
	add.n	a8, a4, a8
	s32i.n	a2, a8, 0
	l32r	a8, .LCPI15_79
	add.n	a8, a4, a8
	s32i.n	a2, a8, 0
	l32r	a8, .LCPI15_80
	add.n	a8, a4, a8
	movi.n	a9, -1
	s32i.n	a9, a8, 0
	l32r	a8, .LCPI15_67
	add.n	a8, a4, a8
	addi.n	a9, a15, 1
	s32i.n	a9, a8, 0
	l32i	a9, a1, 156
	bltui	a10, 8, .LBB15_99
	j	.LBB15_309
.LBB15_99:
	_slli	a8, a10, 4
	add.n	a8, a9, a8
	add.n	a8, a8, a6
	l32r	a9, .LCPI15_83
	add.n	a9, a8, a9
	s8i	a2, a9, 0
	l32r	a9, .LCPI15_84
	add.n	a9, a8, a9
	s32i.n	a15, a9, 0
	l32r	a9, .LCPI15_85
	add.n	a8, a8, a9
	movi.n	a9, 2
	s32i.n	a9, a8, 0
	l32r	a8, .LCPI15_13
	add.n	a8, a4, a8
	l32i.n	a9, a8, 0
	addi.n	a9, a9, 1
	s32i.n	a9, a8, 0
	movi.n	a8, 1
	mov.n	a9, a7
	j	.LBB15_276
.LBB15_100:
	movi.n	a9, 3
	xor	a9, a7, a9
	or	a9, a9, a2
	bnez	a9, .LBB15_179
	movi.n	a9, 48
	mull	a8, a8, a9
	add.n	a3, a13, a8
	l32i.n	a8, a3, 4
	l32i.n	a9, a3, 0
	and	a8, a9, a8
	bnei	a8, -1, .LBB15_102
	j	.LBB15_294
.LBB15_102:
	l32i.n	a8, a3, 16
	movi.n	a7, 1
	and	a8, a8, a7
	beqz	a8, .LBB15_179
	l32i.n	a11, a3, 28
	l32i.n	a10, a3, 24
	l32i.n	a8, a3, 32
	s32i	a8, a1, 160
	l32i	a13, a1, 180
	l32i	a12, a1, 176
	l32r	a8, .LCPI15_123
	callx8	a8
	mov.n	a6, a10
	movi.n	a2, 0
	l32r	a8, .LCPI15_124
	s32i	a11, a1, 144
	mov.n	a12, a2
	mov.n	a13, a2
	callx8	a8
	blt	a2, a10, .LBB15_104
	j	.LBB15_176
.LBB15_104:
	s32i.n	a6, a3, 24
	movi.n	a8, 0
	s32i.n	a8, a3, 20
	s32i.n	a7, a3, 16
	l32i	a8, a1, 144
	s32i.n	a8, a3, 28
	j	.LBB15_179
.LBB15_105:
	movi	a8, 168
	add.n	a8, a1, a8
	addi	a11, a8, 0
	add.n	a9, a11, a4
	movi.n	a8, 2
	s8i	a8, a9, 0
	l32i	a9, a1, 112
	l16ui	a9, a9, 176
	movi.n	a10, 0
	s32i	a10, a1, 500
	bne	a9, a10, .LBB15_107
	movi.n	a8, 1
.LBB15_107:
	s32i	a8, a1, 504
	movi	a12, 344
	l32r	a8, .LCPI15_64
	j	.LBB15_190
.LBB15_108:
	movi.n	a8, 0
	l16ui	a9, a1, 508
	j	.LBB15_110
.LBB15_109:
	addi	a8, a8, 16
	l32r	a10, .LCPI15_49
	bne	a8, a10, .LBB15_110
	j	.LBB15_175
.LBB15_110:
	add.n	a10, a13, a8
	l32r	a11, .LCPI15_4
	add.n	a11, a10, a11
	l32i.n	a11, a11, 0
	beqi	a11, -1, .LBB15_109
	l32r	a11, .LCPI15_7
	and	a11, a9, a11
	l32r	a12, .LCPI15_48
	add.n	a12, a10, a12
	l16ui	a12, a12, 0
	bne	a12, a11, .LBB15_109
	l32r	a11, .LCPI15_4
	add.n	a10, a10, a11
	movi.n	a11, -1
	s32i.n	a11, a10, 0
	j	.LBB15_109
.LBB15_113:
	movi	a8, 168
	add.n	a8, a1, a8
	addi	a11, a8, 0
	add.n	a8, a11, a6
	movi.n	a9, 2
	s8i	a9, a8, 0
	movi	a12, 344
	l32r	a8, .LCPI15_51
	l32i	a10, a1, 152
	callx8	a8
	movi.n	a9, 0
	l16ui	a10, a1, 508
	l32i	a14, a1, 156
	j	.LBB15_115
.LBB15_114:
	addi	a9, a9, 16
	l32r	a8, .LCPI15_49
	bne	a9, a8, .LBB15_115
	j	.LBB15_191
.LBB15_115:
	add.n	a8, a14, a9
	l32r	a11, .LCPI15_4
	add.n	a11, a8, a11
	l32i.n	a11, a11, 0
	beqi	a11, -1, .LBB15_114
	l32r	a12, .LCPI15_7
	and	a12, a10, a12
	l32r	a13, .LCPI15_48
	add.n	a13, a8, a13
	l16ui	a13, a13, 0
	bne	a13, a12, .LBB15_114
	l32r	a12, .LCPI15_7
	and	a12, a3, a12
	l32r	a13, .LCPI15_47
	add.n	a13, a8, a13
	l16ui	a13, a13, 0
	bne	a13, a12, .LBB15_114
	l32r	a12, .LCPI15_52
	add.n	a12, a8, a12
	l8ui	a12, a12, 0
	beqi	a12, 1, .LBB15_114
	l32r	a9, .LCPI15_52
	add.n	a9, a8, a9
	movi.n	a10, 1
	s8i	a10, a9, 0
	and	a9, a11, a10
	bnez	a9, .LBB15_191
	j	.LBB15_292
.LBB15_120:
	l32i	a15, a1, 188
	l32i	a8, a1, 184
	s32i	a8, a1, 164
	l32i	a8, a1, 180
	s32i	a8, a1, 160
	l32i	a4, a1, 176
	l32i	a8, a1, 208
	l32i	a9, a1, 204
	movi.n	a10, 0
	l16ui	a11, a1, 508
	j	.LBB15_122
.LBB15_121:
	add.n	a10, a10, a5
	movi.n	a2, 0
	l32r	a12, .LCPI15_11
	bne	a10, a12, .LBB15_122
	j	.LBB15_285
.LBB15_122:
	l32i	a12, a1, 156
	add.n	a12, a12, a10
	l32r	a13, .LCPI15_8
	add.n	a13, a12, a13
	l32i.n	a13, a13, 0
	l32r	a14, .LCPI15_9
	add.n	a14, a12, a14
	l32i.n	a14, a14, 0
	and	a13, a14, a13
	beqi	a13, -1, .LBB15_121
	l32r	a13, .LCPI15_54
	add.n	a13, a12, a13
	l8ui	a13, a13, 0
	bnei	a13, 1, .LBB15_121
	l32r	a13, .LCPI15_7
	and	a13, a11, a13
	l32r	a14, .LCPI15_40
	add.n	a14, a12, a14
	l16ui	a14, a14, 0
	bne	a14, a13, .LBB15_121
	l32r	a13, .LCPI15_7
	and	a13, a3, a13
	l32r	a14, .LCPI15_55
	add.n	a14, a12, a14
	l16ui	a14, a14, 0
	bne	a14, a13, .LBB15_121
	l32r	a10, .LCPI15_10
	add.n	a10, a12, a10
	l32i.n	a11, a10, 0
	movi.n	a12, 0
	j	.LBB15_128
.LBB15_127:
	add.n	a12, a12, a5
	movi.n	a2, 0
	l32r	a10, .LCPI15_11
	bne	a12, a10, .LBB15_128
	j	.LBB15_285
.LBB15_128:
	l32i	a10, a1, 156
	add.n	a10, a10, a12
	l32r	a13, .LCPI15_8
	add.n	a13, a10, a13
	l32i.n	a13, a13, 0
	l32r	a14, .LCPI15_9
	add.n	a14, a10, a14
	l32i.n	a14, a14, 0
	and	a13, a14, a13
	beqi	a13, -1, .LBB15_127
	l32r	a13, .LCPI15_10
	add.n	a13, a10, a13
	l32i.n	a13, a13, 0
	bne	a13, a11, .LBB15_127
	l32r	a11, .LCPI15_8
	add.n	a11, a10, a11
	l32i.n	a11, a11, 0
	l32r	a12, .LCPI15_9
	add.n	a12, a10, a12
	l32i.n	a12, a12, 0
	and	a11, a12, a11
	bnei	a11, -1, .LBB15_131
	j	.LBB15_303
.LBB15_131:
	movi.n	a2, 0
	l32i	a11, a1, 104
	bltu	a9, a11, .LBB15_132
	j	.LBB15_285
.LBB15_132:
	l32i	a11, a1, 68
	bltu	a9, a11, .LBB15_133
	j	.LBB15_285
.LBB15_133:
	l32r	a11, .LCPI15_12
	add.n	a10, a10, a11
	l32i.n	a11, a10, 0
	movi.n	a10, 48
	mull	a12, a9, a10
	l32i	a13, a1, 64
	add.n	a13, a13, a12
	l8ui	a12, a13, 40
	bnez	a12, .LBB15_134
	j	.LBB15_252
.LBB15_134:
	movi.n	a12, 56
	mull	a9, a9, a12
	l32i	a12, a1, 100
	add.n	a9, a12, a9
	l8ui	a9, a9, 52
	l8ui	a12, a13, 43
	movi.n	a14, 1
	and	a15, a9, a14
	movi.n	a9, -3
	bnez	a15, .LBB15_141
	addi.n	a8, a8, -1
	bltui	a8, 2, .LBB15_136
	j	.LBB15_285
.LBB15_136:
	l8ui	a15, a13, 41
	and	a4, a15, a14
	movi.n	a15, 2
	movi.n	a7, 0
	mov.n	a5, a7
	bne	a4, a7, .LBB15_138
	mov.n	a5, a15
.LBB15_138:
	l8ui	a13, a13, 42
	and	a13, a13, a14
	bne	a13, a7, .LBB15_140
	mov.n	a15, a5
.LBB15_140:
	mull	a8, a8, a10
	l32i.n	a13, a1, 60
	add.n	a8, a13, a8
	l32i.n	a13, a8, 0
	and	a13, a13, a9
	or	a13, a13, a15
	s32i.n	a13, a8, 0
.LBB15_141:
	addi.n	a8, a11, -1
	bltui	a8, 2, .LBB15_142
	j	.LBB15_285
.LBB15_142:
	_slli	a11, a12, 1
	movi	a12, 254
	and	a11, a11, a12
	mull	a8, a8, a10
	l32i.n	a10, a1, 60
	add.n	a8, a10, a8
	l32i.n	a10, a8, 0
	and	a9, a10, a9
	or	a9, a9, a11
	s32i.n	a9, a8, 0
	j	.LBB15_261
.LBB15_143:
	movi	a8, 168
	add.n	a8, a1, a8
	addi	a11, a8, 0
	add.n	a8, a11, a6
	movi.n	a9, 3
	s8i	a9, a8, 0
	movi	a12, 344
	l32r	a8, .LCPI15_50
	l32i	a10, a1, 152
	callx8	a8
	movi.n	a8, 1
	and	a8, a7, a8
	bnez	a8, .LBB15_191
	j	.LBB15_285
.LBB15_144:
	l16ui	a3, a7, 42
.LBB15_145:
	l32i	a8, a1, 180
	s32i	a8, a1, 144
	l32i	a8, a1, 176
	s32i	a8, a1, 160
	l32i	a8, a1, 92
	beqz	a8, .LBB15_163
	l32i	a8, a1, 188
	s32i	a8, a1, 124
	l32i	a8, a1, 184
	s32i	a8, a1, 120
	l16ui	a4, a1, 508
	l32i	a9, a1, 84
	l32i	a8, a1, 80
	j	.LBB15_148
.LBB15_147:
	addi	a9, a9, -12
	addi.n	a8, a8, 12
	beqz	a9, .LBB15_163
.LBB15_148:
	l32r	a10, .LCPI15_7
	and	a10, a3, a10
	l16ui	a11, a8, 4
	bne	a11, a10, .LBB15_147
	addi	a10, a8, -4
	l16ui	a10, a10, 0
	bnei	a10, 1, .LBB15_151
	l32r	a10, .LCPI15_7
	and	a10, a4, a10
	addi	a11, a8, -2
	l16ui	a11, a11, 0
	bne	a11, a10, .LBB15_147
.LBB15_151:
	l32i.n	a8, a8, 0
	s32i.n	a8, a1, 52
	s32i.n	a2, a7, 20
	s32i.n	a2, a7, 16
	movi	a8, 168
	add.n	a8, a1, a8
	addi	a11, a8, 0
	add.n	a8, a11, a6
	s8i	a5, a8, 0
	movi	a12, 344
	l32r	a8, .LCPI15_140
	l32i	a10, a1, 152
	callx8	a8
	l32i.n	a9, a1, 52
	l32i	a8, a1, 76
	bltu	a9, a8, .LBB15_152
	j	.LBB15_285
.LBB15_152:
	_slli	a8, a9, 4
	l32i	a9, a1, 72
	add.n	a6, a9, a8
	l32i.n	a12, a6, 8
	movi	a8, 512
	add.n	a8, a1, a8
	addi	a10, a8, 0
	l32r	a8, .LCPI15_141
	l32i	a11, a1, 88
	callx8	a8
	l32i	a8, a1, 572
	l32i	a9, a1, 568
	and	a8, a9, a8
	bnei	a8, -1, .LBB15_153
	j	.LBB15_285
.LBB15_153:
	s32i	a5, a1, 152
	l32i.n	a8, a7, 4
	l32i.n	a9, a7, 0
	and	a8, a9, a8
	bnei	a8, -1, .LBB15_154
	j	.LBB15_298
.LBB15_154:
	l32i	a8, a1, 556
	s32i.n	a8, a1, 48
	l32i	a8, a1, 552
	s32i.n	a8, a1, 44
	l32i	a5, a1, 532
	l32i	a2, a1, 528
	movi.n	a8, 0
	s32i.n	a8, a7, 4
	l32i	a8, a1, 152
	s32i.n	a8, a7, 0
	l32r	a8, .LCPI15_142
	mov.n	a10, a5
	callx8	a8
	l32r	a8, .LCPI15_143
	l32i.n	a12, a1, 44
	l32i.n	a13, a1, 48
	callx8	a8
	s32i.n	a11, a7, 12
	s32i.n	a10, a7, 8
	bnez	a5, .LBB15_155
	j	.LBB15_308
.LBB15_155:
	l32i.n	a8, a2, 0
	l32i.n	a9, a2, 4
	s16i	a3, a6, 12
	s32i.n	a9, a6, 4
	s32i.n	a8, a6, 0
	movi.n	a2, 0
	l32r	a8, .LCPI15_144
	l32i	a5, a1, 120
	mov.n	a10, a5
	l32i	a6, a1, 124
	mov.n	a11, a6
	mov.n	a12, a2
	mov.n	a13, a2
	callx8	a8
	bgei	a10, 1, .LBB15_156
	j	.LBB15_239
.LBB15_156:
	movi.n	a9, 0
	mov.n	a8, a9
	l32i	a13, a1, 156
	l32i	a14, a1, 152
	j	.LBB15_158
.LBB15_157:
	addi	a9, a9, 16
	addi.n	a8, a8, 1
	l32r	a10, .LCPI15_49
	bne	a9, a10, .LBB15_158
	j	.LBB15_240
.LBB15_158:
	add.n	a10, a13, a9
	l32r	a11, .LCPI15_4
	add.n	a11, a10, a11
	l32i.n	a11, a11, 0
	beqi	a11, -1, .LBB15_157
	l32r	a11, .LCPI15_7
	and	a11, a4, a11
	l32r	a12, .LCPI15_48
	add.n	a12, a10, a12
	l16ui	a12, a12, 0
	bne	a12, a11, .LBB15_157
	l32r	a11, .LCPI15_47
	add.n	a10, a10, a11
	l16ui	a10, a10, 0
	l32r	a11, .LCPI15_7
	and	a12, a3, a11
	and	a10, a10, a11
	bne	a10, a12, .LBB15_157
.LBB15_161:
	_slli	a8, a8, 4
	l32i	a9, a1, 96
	add.n	a9, a9, a8
	movi.n	a8, 0
	s8i	a8, a9, 12
	s16i	a3, a9, 10
	s16i	a4, a9, 8
	l32i	a10, a1, 144
	s32i.n	a10, a9, 4
	l32i	a10, a1, 160
	s32i.n	a10, a9, 0
	l32i.n	a9, a7, 4
	l32i.n	a10, a7, 0
	and	a9, a10, a9
	bnei	a9, -1, .LBB15_162
	j	.LBB15_301
.LBB15_162:
	s32i.n	a5, a7, 24
	s32i.n	a8, a7, 20
	s32i.n	a14, a7, 16
	l32i.n	a8, a1, 52
	s32i.n	a8, a7, 32
	s32i.n	a6, a7, 28
	j	.LBB15_191
.LBB15_163:
	movi.n	a8, 0
	s32i.n	a8, a7, 20
	s32i.n	a8, a7, 16
	movi	a8, 168
	add.n	a8, a1, a8
	addi	a11, a8, 0
	add.n	a8, a11, a6
	s8i	a5, a8, 0
	movi	a12, 344
	l32r	a8, .LCPI15_152
	l32i	a10, a1, 152
	callx8	a8
	l32i	a2, a1, 144
	l32i	a8, a1, 160
	bnez	a8, .LBB15_191
	j	.LBB15_285
.LBB15_164:
	movi.n	a9, 0
	l16ui	a8, a1, 508
	l32r	a10, .LCPI15_11
	bne	a9, a10, .LBB15_166
	j	.LBB15_170
.LBB15_165:
	add.n	a9, a9, a5
	l32r	a10, .LCPI15_11
	beq	a9, a10, .LBB15_170
.LBB15_166:
	add.n	a10, a13, a9
	l32r	a11, .LCPI15_8
	add.n	a11, a10, a11
	l32i.n	a11, a11, 0
	l32r	a12, .LCPI15_9
	add.n	a12, a10, a12
	l32i.n	a12, a12, 0
	and	a11, a12, a11
	beqi	a11, -1, .LBB15_165
	l32r	a11, .LCPI15_7
	and	a11, a8, a11
	l32r	a12, .LCPI15_40
	add.n	a12, a10, a12
	l16ui	a12, a12, 0
	bne	a12, a11, .LBB15_165
	l32r	a11, .LCPI15_54
	add.n	a11, a10, a11
	l8ui	a11, a11, 0
	bnei	a11, 1, .LBB15_165
	l32r	a11, .LCPI15_54
	add.n	a10, a10, a11
	movi.n	a11, 0
	s8i	a11, a10, 0
	add.n	a9, a9, a5
	l32r	a10, .LCPI15_11
	bne	a9, a10, .LBB15_166
.LBB15_170:
	movi.n	a9, 0
	j	.LBB15_172
.LBB15_171:
	addi	a9, a9, 16
	l32r	a10, .LCPI15_49
	beq	a9, a10, .LBB15_175
.LBB15_172:
	add.n	a10, a13, a9
	l32r	a11, .LCPI15_4
	add.n	a11, a10, a11
	l32i.n	a11, a11, 0
	beqi	a11, -1, .LBB15_171
	l32r	a11, .LCPI15_7
	and	a11, a8, a11
	l32r	a12, .LCPI15_48
	add.n	a12, a10, a12
	l16ui	a12, a12, 0
	bne	a12, a11, .LBB15_171
	l32r	a11, .LCPI15_4
	add.n	a10, a10, a11
	movi.n	a11, -1
	s32i.n	a11, a10, 0
	j	.LBB15_171
.LBB15_175:
	movi.n	a2, -1
	l32i	a8, a1, 152
	s32i.n	a2, a8, 0
	s32i.n	a2, a8, 4
	l32i	a9, a1, 132
	l32i.n	a8, a9, 0
	addi.n	a8, a8, -1
	s32i.n	a8, a9, 0
	movi	a8, 342
	movi	a9, 168
	add.n	a9, a1, a9
	addi	a9, a9, 0
	add.n	a8, a9, a8
	l8ui	a8, a8, 0
	beqz	a8, .LBB15_191
	j	.LBB15_285
.LBB15_176:
	l16ui	a11, a1, 508
	l32i	a8, a1, 112
	s32i.n	a8, a1, 0
	movi.n	a13, 1
	l32r	a8, .LCPI15_125
	l32i	a10, a1, 156
	l32i	a12, a1, 160
	l32i	a15, a1, 88
	callx8	a8
	l32i	a9, a1, 164
	and	a8, a10, a9
	beq	a8, a9, .LBB15_177
	j	.LBB15_285
.LBB15_177:
	l32i.n	a8, a3, 4
	l32i.n	a9, a3, 0
	and	a8, a9, a8
	bnei	a8, -1, .LBB15_178
	j	.LBB15_299
.LBB15_178:
	movi.n	a8, 0
	s32i.n	a8, a3, 20
	s32i.n	a8, a3, 16
.LBB15_179:
	l16ui	a7, a1, 508
	movi	a8, 512
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi.n	a6, 0
	movi	a12, 256
	l32r	a8, .LCPI15_128
	mov.n	a11, a6
	callx8	a8
	l32i	a12, a1, 156
	l32r	a10, .LCPI15_9
.LBB15_180:
	mov.n	a8, a10
	j	.LBB15_182
.LBB15_181:
	add.n	a8, a8, a5
	l32r	a9, .LCPI15_3
	beq	a8, a9, .LBB15_187
.LBB15_182:
	add.n	a9, a12, a8
	l32i.n	a10, a9, 4
	l32i.n	a11, a9, 0
	and	a10, a11, a10
	beqi	a10, -1, .LBB15_181
	movi	a10, 328
	add.n	a10, a9, a10
	l8ui	a10, a10, 0
	bnei	a10, 1, .LBB15_181
	l32r	a10, .LCPI15_7
	and	a10, a7, a10
	l16ui	a11, a9, 324
	bne	a11, a10, .LBB15_181
	bnei	a6, 64, .LBB15_186
	j	.LBB15_307
.LBB15_186:
	add.n	a10, a8, a5
	movi	a11, 512
	add.n	a11, a1, a11
	addi	a11, a11, 0
	addx4	a11, a6, a11
	l32i	a9, a9, 312
	s32i.n	a9, a11, 0
	addi.n	a6, a6, 1
	l32r	a9, .LCPI15_129
	bne	a8, a9, .LBB15_180
	j	.LBB15_188
.LBB15_187:
	movi.n	a8, 65
	bltu	a6, a8, .LBB15_188
	j	.LBB15_293
.LBB15_188:
	bltui	a6, 2, .LBB15_189
	j	.LBB15_281
.LBB15_189:
	movi	a8, 512
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi	a12, 256
	l32r	a8, .LCPI15_136
	l32i	a10, a1, 108
	callx8	a8
	movi	a8, 168
	add.n	a8, a1, a8
	addi	a11, a8, 0
	add.n	a8, a11, a4
	movi.n	a9, 1
	s8i	a9, a8, 0
	s32i	a6, a1, 496
	movi	a12, 344
	l32r	a8, .LCPI15_137
.LBB15_190:
	l32i	a10, a1, 152
	callx8	a8
.LBB15_191:
	l32i	a13, a1, 132
	l32i.n	a6, a13, 0
	addi.n	a10, a6, -1
	movi.n	a8, 15
	l32i	a14, a1, 140
	l32i	a15, a1, 128
	l32i	a9, a1, 136
	bltu	a8, a10, .LBB15_313
	j	.LBB15_5
.LBB15_313:
	j	.LBB15_304
.LBB15_192:
	movi.n	a9, 1
.LBB15_193:
	bgeu	a7, a9, .LBB15_191
	bnei	a6, 2, .LBB15_191
	l32i	a9, a1, 112
	s16i	a8, a9, 176
	j	.LBB15_191
.LBB15_196:
	l32r	a8, .LCPI15_25
	add.n	a8, a4, a8
	l32i.n	a8, a8, 0
	beqz	a8, .LBB15_243
	l32r	a8, .LCPI15_26
	add.n	a8, a4, a8
	l32i.n	a8, a8, 0
	l32i	a9, a1, 104
	bltu	a8, a9, .LBB15_198
	j	.LBB15_286
.LBB15_198:
	movi.n	a9, 56
	mull	a8, a8, a9
	l32i	a9, a1, 100
	add.n	a9, a9, a8
	movi.n	a8, 0
	s8i	a8, a9, 52
	l32r	a9, .LCPI15_18
	add.n	a9, a4, a9
	movi.n	a10, 1
	s32i.n	a10, a9, 0
	l32r	a9, .LCPI15_79
	add.n	a9, a4, a9
	s32i.n	a10, a9, 0
	l32r	a9, .LCPI15_87
	add.n	a9, a4, a9
	l32r	a10, .LCPI15_20
	add.n	a10, a4, a10
	l32i.n	a10, a10, 0
	s32i.n	a10, a9, 0
	j	.LBB15_275
.LBB15_199:
	l32r	a8, .LCPI15_12
	add.n	a8, a4, a8
	l32i.n	a8, a8, 0
	addi.n	a3, a8, -1
	bltui	a3, 2, .LBB15_200
	j	.LBB15_286
.LBB15_200:
	s32i	a7, a1, 144
	l32i	a12, a1, 176
	movi.n	a8, 1
	movi.n	a2, 0
	mov.n	a10, a8
	beq	a12, a2, .LBB15_202
	mov.n	a10, a2
.LBB15_202:
	l32i	a13, a1, 180
	l32r	a9, .LCPI15_88
	and	a9, a13, a9
	sub	a14, a9, a10
	l32r	a15, .LCPI15_89
	mov.n	a7, a8
	bltu	a14, a15, .LBB15_206
	mov.n	a7, a2
	s32i	a11, a1, 120
	mov.n	a10, a8
	beq	a12, a2, .LBB15_207
.LBB15_204:
	mov.n	a11, a10
	beq	a14, a15, .LBB15_208
.LBB15_205:
	mov.n	a11, a7
	mov.n	a14, a8
	bge	a13, a2, .LBB15_209
	j	.LBB15_210
.LBB15_206:
	s32i	a11, a1, 120
	mov.n	a10, a8
	bne	a12, a2, .LBB15_204
.LBB15_207:
	mov.n	a10, a2
	mov.n	a11, a10
	bne	a14, a15, .LBB15_205
.LBB15_208:
	mov.n	a14, a8
	blt	a13, a2, .LBB15_210
.LBB15_209:
	mov.n	a14, a2
.LBB15_210:
	l32r	a7, .LCPI15_69
	xor	a15, a9, a7
	or	a5, a12, a15
	mov.n	a15, a8
	beq	a5, a2, .LBB15_214
	mov.n	a15, a2
	mov.n	a5, a8
	bge	a7, a9, .LBB15_215
.LBB15_212:
	beq	a9, a7, .LBB15_216
.LBB15_213:
	mov.n	a10, a5
	l32r	a7, .LCPI15_90
	add.n	a9, a9, a7
	l32r	a7, .LCPI15_91
	bgeu	a9, a7, .LBB15_217
	j	.LBB15_218
.LBB15_214:
	mov.n	a5, a8
	blt	a7, a9, .LBB15_212
.LBB15_215:
	mov.n	a5, a2
	bne	a9, a7, .LBB15_213
.LBB15_216:
	l32r	a7, .LCPI15_90
	add.n	a9, a9, a7
	l32r	a7, .LCPI15_91
	bltu	a9, a7, .LBB15_218
.LBB15_217:
	mov.n	a8, a2
.LBB15_218:
	and	a9, a11, a14
	or	a9, a9, a15
	or	a9, a9, a10
	and	a8, a8, a14
	or	a8, a9, a8
	bnez	a8, .LBB15_285
	l32r	a8, .LCPI15_13
	add.n	a8, a4, a8
	l32i.n	a10, a8, 0
	bnei	a10, 8, .LBB15_220
	j	.LBB15_285
.LBB15_220:
	l32r	a8, .LCPI15_67
	add.n	a8, a4, a8
	l32i.n	a9, a8, 0
	bnei	a9, -1, .LBB15_221
	j	.LBB15_285
.LBB15_221:
	l32r	a8, .LCPI15_25
	add.n	a8, a4, a8
	l32i.n	a8, a8, 0
	beqi	a8, 1, .LBB15_222
	j	.LBB15_274
.LBB15_222:
	s32i.n	a10, a1, 8
	s32i.n	a9, a1, 12
	l32r	a8, .LCPI15_26
	add.n	a8, a4, a8
	l32i.n	a9, a8, 0
	l32i	a8, a1, 104
	s32i.n	a9, a1, 52
	bltu	a9, a8, .LBB15_223
	j	.LBB15_285
.LBB15_223:
	l32r	a8, .LCPI15_70
	add.n	a7, a4, a8
	l32i.n	a10, a7, 0
	l32r	a8, .LCPI15_68
	add.n	a5, a4, a8
	l32i.n	a11, a5, 0
	l32r	a8, .LCPI15_92
	callx8	a8
	s32i.n	a10, a7, 0
	s32i.n	a11, a5, 0
	l32r	a8, .LCPI15_93
	add.n	a8, a4, a8
	l32i.n	a12, a8, 0
	l32r	a8, .LCPI15_94
	add.n	a8, a4, a8
	l32i.n	a13, a8, 0
	l32r	a8, .LCPI15_95
	callx8	a8
	mov.n	a12, a10
	mov.n	a13, a11
	movi.n	a7, 0
	l32r	a5, .LCPI15_96
	l32r	a8, .LCPI15_97
	mov.n	a10, a7
	mov.n	a11, a5
	callx8	a8
	mov.n	a2, a10
	l32r	a8, .LCPI15_98
	s32i.n	a11, a1, 48
	s32i	a7, a1, 160
	mov.n	a12, a7
	mov.n	a13, a5
	callx8	a8
	movi.n	a8, -1
	s32i.n	a2, a1, 24
	bge	a8, a10, .LBB15_225
	l32i	a2, a1, 160
.LBB15_225:
	s32i.n	a3, a1, 32
	l32i.n	a7, a1, 48
	s32i	a8, a1, 124
	s32i.n	a10, a1, 44
	bge	a8, a10, .LBB15_227
	mov.n	a7, a5
.LBB15_227:
	l32r	a8, .LCPI15_99
	l32i	a10, a1, 160
	mov.n	a11, a5
	mov.n	a3, a2
	mov.n	a12, a3
	mov.n	a13, a7
	callx8	a8
	mov.n	a5, a10
	mov.n	a2, a11
	l32r	a8, .LCPI15_17
	add.n	a8, a4, a8
	l32i.n	a10, a8, 0
	l32r	a8, .LCPI15_100
	s32i.n	a10, a1, 20
	callx8	a8
	mov.n	a12, a10
	mov.n	a13, a11
	l32r	a8, .LCPI15_101
	mov.n	a10, a5
	mov.n	a11, a2
	callx8	a8
	mov.n	a5, a10
	mov.n	a2, a11
	l32r	a8, .LCPI15_20
	add.n	a8, a4, a8
	l32i.n	a8, a8, 0
	s32i.n	a8, a1, 16
	addi.n	a10, a8, 1
	l32r	a8, .LCPI15_102
	callx8	a8
	mov.n	a12, a10
	mov.n	a13, a11
	l32r	a8, .LCPI15_103
	mov.n	a10, a3
	mov.n	a11, a7
	callx8	a8
	l32r	a8, .LCPI15_104
	mov.n	a12, a5
	mov.n	a13, a2
	callx8	a8
	mov.n	a2, a10
	mov.n	a5, a11
	l32r	a13, .LCPI15_105
	l32r	a8, .LCPI15_106
	l32i	a7, a1, 160
	mov.n	a12, a7
	callx8	a8
	s32i.n	a10, a1, 28
	l32r	a8, .LCPI15_107
	mov.n	a10, a2
	mov.n	a11, a5
	callx8	a8
	mov.n	a3, a10
	l32i.n	a8, a1, 28
	bge	a8, a7, .LBB15_229
	l32r	a3, .LCPI15_108
.LBB15_229:
	l32i.n	a7, a1, 32
	l32r	a12, .LCPI15_109
	l32r	a13, .LCPI15_110
	l32r	a8, .LCPI15_111
	mov.n	a10, a2
	mov.n	a11, a5
	callx8	a8
	l32i	a8, a1, 160
	bge	a8, a10, .LBB15_231
	l32r	a3, .LCPI15_88
.LBB15_231:
	l32r	a8, .LCPI15_112
	mov.n	a10, a2
	mov.n	a11, a5
	mov.n	a12, a2
	mov.n	a13, a5
	callx8	a8
	l32i	a9, a1, 160
	mov.n	a8, a9
	bne	a10, a9, .LBB15_233
	mov.n	a8, a3
.LBB15_233:
	l32i	a9, a1, 124
	l32i.n	a10, a1, 44
	bge	a9, a10, .LBB15_235
	movi.n	a9, 1
	s32i	a9, a1, 160
.LBB15_235:
	l32i	a10, a1, 112
	movi.n	a9, 40
	mull	a9, a7, a9
	add.n	a9, a10, a9
	s32i.n	a9, a1, 44
	l32r	a9, .LCPI15_21
	add.n	a9, a4, a9
	l32i.n	a2, a9, 0
	bne	a8, a2, .LBB15_236
	j	.LBB15_269
.LBB15_236:
	l32r	a9, .LCPI15_79
	add.n	a9, a4, a9
	l32i.n	a9, a9, 0
	s32i	a9, a1, 160
	l32r	a9, .LCPI15_87
	add.n	a9, a4, a9
	l32i.n	a7, a9, 0
	l32r	a9, .LCPI15_21
	add.n	a9, a4, a9
	l32i.n	a10, a1, 20
	max	a8, a10, a8
	l32i.n	a10, a1, 16
	min	a3, a10, a8
	s32i.n	a3, a9, 0
	movi.n	a5, 0
	l32r	a13, .LCPI15_96
	l32r	a8, .LCPI15_113
	l32i.n	a10, a1, 24
	l32i.n	a11, a1, 48
	mov.n	a12, a5
	callx8	a8
	movi.n	a9, 1
	mov.n	a8, a9
	l32i	a11, a1, 124
	bge	a11, a10, .LBB15_237
	j	.LBB15_247
.LBB15_237:
	mov.n	a8, a5
	beq	a7, a2, .LBB15_238
	j	.LBB15_248
.LBB15_238:
	l32r	a10, .LCPI15_80
	add.n	a10, a4, a10
	l32i.n	a11, a10, 0
	beqi	a11, -1, .LBB15_314
	j	.LBB15_249
.LBB15_314:
	j	.LBB15_262
.LBB15_239:
	l32i	a8, a1, 112
	s32i.n	a8, a1, 0
	l32r	a8, .LCPI15_145
	l32i	a10, a1, 156
	mov.n	a11, a4
	l32i.n	a12, a1, 52
	l32i	a13, a1, 160
	l32i	a14, a1, 144
	l32i	a15, a1, 88
	callx8	a8
	l32i	a9, a1, 164
	and	a8, a10, a9
	bne	a8, a9, .LBB15_315
	j	.LBB15_191
.LBB15_315:
	j	.LBB15_285
.LBB15_240:
	movi.n	a9, 0
	mov.n	a8, a9
.LBB15_241:
	l32i	a10, a1, 96
	add.n	a10, a10, a9
	l32i.n	a10, a10, 0
	bnei	a10, -1, .LBB15_242
	j	.LBB15_161
.LBB15_242:
	addi	a9, a9, 16
	addi.n	a8, a8, 1
	movi.n	a2, 0
	l32r	a10, .LCPI15_49
	bne	a9, a10, .LBB15_241
	j	.LBB15_285
.LBB15_243:
	l32r	a8, .LCPI15_13
	add.n	a8, a4, a8
	l32i.n	a10, a8, 0
	movi.n	a2, 0
	bnei	a10, 8, .LBB15_244
	j	.LBB15_285
.LBB15_244:
	l32r	a8, .LCPI15_67
	add.n	a8, a4, a8
	l32i.n	a8, a8, 0
	mov.n	a15, a8
	bnei	a8, -1, .LBB15_245
	j	.LBB15_285
.LBB15_245:
	l32r	a8, .LCPI15_67
	add.n	a8, a4, a8
	addi.n	a9, a15, 1
	s32i.n	a9, a8, 0
	movi.n	a8, 7
	bgeu	a8, a10, .LBB15_246
	j	.LBB15_310
.LBB15_246:
	_slli	a8, a10, 4
	l32i	a9, a1, 156
	add.n	a8, a9, a8
	add.n	a8, a8, a6
	l32r	a9, .LCPI15_83
	add.n	a9, a8, a9
	movi.n	a10, 0
	s8i	a10, a9, 0
	l32r	a9, .LCPI15_84
	add.n	a9, a8, a9
	s32i.n	a15, a9, 0
	l32r	a9, .LCPI15_85
	add.n	a9, a8, a9
	movi.n	a8, 1
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI15_13
	add.n	a9, a4, a9
	l32i.n	a10, a9, 0
	addi.n	a10, a10, 1
	s32i.n	a10, a9, 0
	mov.n	a9, a7
	j	.LBB15_276
.LBB15_247:
	bne	a7, a2, .LBB15_248
	j	.LBB15_238
.LBB15_248:
	mov.n	a9, a5
	l32r	a10, .LCPI15_80
	add.n	a10, a4, a10
	l32i.n	a11, a10, 0
	bnei	a11, -1, .LBB15_249
	j	.LBB15_262
.LBB15_249:
	movi.n	a10, 1
	and	a11, a11, a10
	beqz	a11, .LBB15_262
	l32r	a11, .LCPI15_16
	add.n	a11, a4, a11
	l32i.n	a11, a11, 0
	l32i.n	a12, a1, 52
	beq	a3, a11, .LBB15_251
	j	.LBB15_263
.LBB15_251:
	l32r	a11, .LCPI15_114
	add.n	a11, a4, a11
	l32i.n	a12, a11, 0
	l32r	a11, .LCPI15_25
	add.n	a11, a4, a11
	s32i.n	a10, a11, 0
	l32r	a10, .LCPI15_26
	add.n	a10, a4, a10
	s32i.n	a12, a10, 0
	l32r	a10, .LCPI15_80
	add.n	a10, a4, a10
	l32i	a11, a1, 124
	s32i.n	a11, a10, 0
	j	.LBB15_263
.LBB15_252:
	mov.n	a3, a15
	movi.n	a5, 1
	and	a8, a7, a5
	beqz	a8, .LBB15_261
	addi.n	a8, a11, -1
	bltui	a8, 2, .LBB15_254
	j	.LBB15_285
.LBB15_254:
	mull	a8, a8, a10
	l32i.n	a9, a1, 56
	add.n	a7, a9, a8
	l32i.n	a10, a7, 0
	l32i.n	a11, a7, 4
	l32r	a8, .LCPI15_56
	mov.n	a12, a4
	l32i	a13, a1, 160
	callx8	a8
	beqz	a10, .LBB15_257
	l32i.n	a8, a7, 44
	or	a9, a8, a5
	s32i.n	a9, a7, 44
	l32r	a9, .LCPI15_57
	and	a9, a8, a9
	beqz	a9, .LBB15_257
	l32r	a9, .LCPI15_58
	or	a8, a8, a9
	s32i.n	a8, a7, 44
.LBB15_257:
	s32i.n	a4, a7, 0
	l32i	a8, a1, 160
	s32i.n	a8, a7, 4
	l32i.n	a10, a7, 8
	l32i.n	a11, a7, 12
	l32r	a8, .LCPI15_59
	l32i	a12, a1, 164
	mov.n	a13, a3
	callx8	a8
	beqz	a10, .LBB15_260
	l32i.n	a8, a7, 44
	or	a9, a8, a5
	s32i.n	a9, a7, 44
	l32r	a9, .LCPI15_57
	and	a9, a8, a9
	beqz	a9, .LBB15_260
	l32r	a9, .LCPI15_58
	or	a8, a8, a9
	s32i.n	a8, a7, 44
.LBB15_260:
	l32i	a8, a1, 164
	s32i.n	a8, a7, 8
	s32i.n	a3, a7, 12
.LBB15_261:
	movi	a8, 168
	add.n	a8, a1, a8
	addi	a11, a8, 0
	add.n	a8, a11, a6
	movi.n	a9, 1
	s8i	a9, a8, 0
	movi	a12, 344
	l32r	a8, .LCPI15_60
	j	.LBB15_190
.LBB15_262:
	l32i.n	a12, a1, 52
.LBB15_263:
	movi.n	a2, 0
	l32i	a10, a1, 104
	bltu	a12, a10, .LBB15_264
	j	.LBB15_285
.LBB15_264:
	movi.n	a10, 56
	s32i.n	a12, a1, 52
	mull	a10, a12, a10
	l32i	a11, a1, 100
	add.n	a10, a11, a10
	l8ui	a11, a10, 53
	bnez	a11, .LBB15_285
	l32i	a11, a1, 160
	and	a9, a11, a9
	or	a8, a8, a9
	s32i	a8, a1, 160
	bltz	a3, .LBB15_269
	l32i.n	a8, a10, 20
	bgeu	a3, a8, .LBB15_269
	l32i.n	a8, a10, 16
	addx8	a8, a3, a8
	l32i.n	a9, a8, 0
	bnei	a9, 1, .LBB15_269
	l32i.n	a8, a8, 4
	l32i.n	a9, a1, 44
	s32i.n	a8, a9, 36
	movi.n	a8, 1
	s32i.n	a8, a9, 32
	j	.LBB15_270
.LBB15_269:
	movi.n	a8, 1
.LBB15_270:
	l32i	a9, a1, 160
	and	a8, a9, a8
	beqz	a8, .LBB15_274
	movi.n	a2, 0
	l32i	a8, a1, 104
	l32i.n	a9, a1, 52
	bltu	a9, a8, .LBB15_272
	j	.LBB15_285
.LBB15_272:
	movi.n	a8, 56
	mull	a8, a9, a8
	l32i	a9, a1, 100
	add.n	a8, a9, a8
	l8ui	a8, a8, 52
	beqz	a8, .LBB15_277
	movi.n	a8, 3
	l32i.n	a15, a1, 12
	l32i.n	a10, a1, 8
	j	.LBB15_279
.LBB15_274:
	movi.n	a8, 0
	l32i.n	a15, a1, 40
.LBB15_275:
	l32i.n	a9, a1, 36
.LBB15_276:
	s32i.n	a15, a1, 40
	s32i	a15, a1, 488
	s32i.n	a9, a1, 36
	s32i	a9, a1, 484
	s32i	a8, a1, 480
	movi	a8, 168
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi	a12, 344
	l32r	a8, .LCPI15_117
	j	.LBB15_190
.LBB15_277:
	l32r	a8, .LCPI15_115
	l32i	a10, a1, 120
	l32i	a11, a1, 100
	l32i	a12, a1, 104
	l32i.n	a13, a1, 44
	callx8	a8
	l32i	a9, a1, 164
	and	a8, a10, a9
	beq	a8, a9, .LBB15_278
	j	.LBB15_285
.LBB15_278:
	l32r	a8, .LCPI15_13
	add.n	a8, a4, a8
	l32i.n	a10, a8, 0
	l32r	a8, .LCPI15_67
	add.n	a8, a4, a8
	l32i.n	a15, a8, 0
	movi.n	a8, 2
.LBB15_279:
	l32r	a9, .LCPI15_67
	add.n	a9, a4, a9
	addi.n	a11, a15, 1
	s32i.n	a11, a9, 0
	movi.n	a9, 7
	bgeu	a9, a10, .LBB15_280
	j	.LBB15_311
.LBB15_280:
	_slli	a9, a10, 4
	l32i	a10, a1, 156
	add.n	a9, a10, a9
	add.n	a9, a9, a6
	l32r	a10, .LCPI15_83
	add.n	a10, a9, a10
	movi.n	a11, 0
	s8i	a11, a10, 0
	l32r	a10, .LCPI15_84
	add.n	a10, a9, a10
	s32i.n	a15, a10, 0
	l32r	a10, .LCPI15_85
	add.n	a9, a9, a10
	s32i.n	a8, a9, 0
	l32r	a8, .LCPI15_13
	add.n	a8, a4, a8
	l32i.n	a9, a8, 0
	addi.n	a9, a9, 1
	s32i.n	a9, a8, 0
	movi.n	a8, 1
	l32i	a9, a1, 144
	j	.LBB15_276
.LBB15_281:
	movi.n	a8, 21
	bgeu	a6, a8, .LBB15_284
	movi	a8, 512
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi.n	a12, 1
	l32r	a8, .LCPI15_135
.LBB15_283:
	mov.n	a11, a6
	callx8	a8
	j	.LBB15_189
.LBB15_284:
	movi	a8, 512
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi	a8, 772
	add.n	a8, a1, a8
	addi	a12, a8, 0
	l32r	a8, .LCPI15_134
	j	.LBB15_283
.LBB15_285:
	retw.n
.LBB15_286:
	movi.n	a2, 0
	retw.n
.LBB15_287:
	l32i	a2, a1, 116
	retw.n
.LBB15_288:
	l32r	a10, .LCPI15_157
	l32r	a8, .LCPI15_158
	callx8	a8
.LBB15_289:
	l32r	a10, .LCPI15_43
	l32r	a8, .LCPI15_44
	callx8	a8
.LBB15_290:
	l32r	a10, .LCPI15_45
	l32r	a8, .LCPI15_46
	callx8	a8
.LBB15_291:
	l32r	a10, .LCPI15_29
	l32r	a8, .LCPI15_30
	callx8	a8
.LBB15_292:
	l32r	a9, .LCPI15_53
	add.n	a8, a8, a9
	l32i.n	a2, a8, 0
	retw.n
.LBB15_293:
	movi.n	a10, 0
	movi.n	a12, 64
	l32r	a13, .LCPI15_132
	l32r	a8, .LCPI15_133
	mov.n	a11, a6
	callx8	a8
.LBB15_294:
	l32r	a10, .LCPI15_138
	l32r	a8, .LCPI15_139
	callx8	a8
.LBB15_295:
	l32r	a10, .LCPI15_155
	l32r	a8, .LCPI15_156
	callx8	a8
.LBB15_296:
	l32r	a10, .LCPI15_121
	l32r	a8, .LCPI15_122
	callx8	a8
.LBB15_297:
	movi.n	a11, 16
	l32r	a12, .LCPI15_1
	l32r	a8, .LCPI15_2
	callx8	a8
.LBB15_298:
	l32r	a10, .LCPI15_150
	l32r	a8, .LCPI15_151
	callx8	a8
.LBB15_299:
	l32r	a10, .LCPI15_126
	l32r	a8, .LCPI15_127
	callx8	a8
.LBB15_300:
	l32r	a10, .LCPI15_118
	movi.n	a11, 40
	l32r	a12, .LCPI15_119
	l32r	a8, .LCPI15_120
	callx8	a8
.LBB15_301:
	l32r	a10, .LCPI15_146
	l32r	a8, .LCPI15_147
	callx8	a8
.LBB15_302:
	addi.n	a10, a12, -1
	movi.n	a11, 8
	l32r	a12, .LCPI15_14
	l32r	a8, .LCPI15_15
	callx8	a8
.LBB15_303:
	l32r	a10, .LCPI15_61
	l32r	a8, .LCPI15_62
	callx8	a8
.LBB15_304:
	movi.n	a11, 16
	l32r	a12, .LCPI15_153
	l32r	a8, .LCPI15_154
	callx8	a8
.LBB15_305:
	movi.n	a11, 16
	l32r	a12, .LCPI15_38
	l32r	a8, .LCPI15_39
	mov.n	a10, a6
	callx8	a8
.LBB15_306:
	movi.n	a11, 64
	l32r	a12, .LCPI15_65
	l32r	a8, .LCPI15_66
	callx8	a8
.LBB15_307:
	movi.n	a10, 64
	l32r	a12, .LCPI15_130
	l32r	a8, .LCPI15_131
	mov.n	a11, a10
	callx8	a8
.LBB15_308:
	movi.n	a10, 0
	l32r	a12, .LCPI15_148
	l32r	a8, .LCPI15_149
	mov.n	a11, a10
	callx8	a8
.LBB15_309:
	movi.n	a11, 8
	l32r	a12, .LCPI15_81
	l32r	a8, .LCPI15_82
	callx8	a8
.LBB15_310:
	movi.n	a11, 8
	l32r	a12, .LCPI15_81
	l32r	a8, .LCPI15_86
	callx8	a8
.LBB15_311:
	movi.n	a11, 8
	l32r	a12, .LCPI15_81
	l32r	a8, .LCPI15_116
	callx8	a8
.Lfunc_end15:
	.size	wanted_symbols_next, .Lfunc_end15-wanted_symbols_next

	.literal_position
	.literal .LCPI16_0, 65535
	.literal .LCPI16_1, 65920
	.literal .LCPI16_2, 65924
	.literal .LCPI16_3, .Lanon.260888f27f1a08777b466ad23a17c2a5.26
	.literal .LCPI16_4, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI16_5, 58372
	.literal .LCPI16_6, 58368
	.literal .LCPI16_7, 58388
	.literal .LCPI16_8, 58384
	.literal .LCPI16_9, 58392
	.literal .LCPI16_10, 58380
	.literal .LCPI16_11, 58376
	.literal .LCPI16_12, 58424
	.literal .LCPI16_13, memset
	.literal .LCPI16_14, 58710
	.literal .LCPI16_15, 58708
	.literal .LCPI16_16, 58704
	.literal .LCPI16_17, 58700
	.literal .LCPI16_18, 58696
	.literal .LCPI16_19, 58692
	.section	.text.wanted_symbols_next,"ax",@progbits
	.section	.text.wanted_symbols_play,"ax",@progbits
	.global	wanted_symbols_play
	.p2align	2
	.type	wanted_symbols_play,@function
wanted_symbols_play:
	entry	a1, 48
	mov.n	a8, a2
	l32r	a9, .LCPI16_0
	and	a9, a3, a9
	movi.n	a2, 0
	beqz	a9, .LBB16_7
	addi.n	a9, a3, -1
	l32r	a10, .LCPI16_0
	and	a10, a9, a10
	movi	a11, 767
	bgeu	a11, a10, .LBB16_2
	j	.LBB16_7
.LBB16_2:
	l32r	a10, .LCPI16_0
	and	a9, a9, a10
	movi.n	a10, 48
	mull	a9, a9, a10
	add.n	a9, a8, a9
	l32i.n	a10, a9, 4
	l32i.n	a9, a9, 0
	and	a9, a9, a10
	bnei	a9, -1, .LBB16_3
	j	.LBB16_7
.LBB16_3:
	l32r	a9, .LCPI16_1
	add.n	a6, a8, a9
	l32i.n	a10, a6, 0
	bnei	a10, 16, .LBB16_4
	j	.LBB16_7
.LBB16_4:
	s32i.n	a3, a1, 0
	l32r	a9, .LCPI16_2
	add.n	a9, a8, a9
	l32i.n	a3, a9, 0
	bnei	a3, -1, .LBB16_5
	j	.LBB16_7
.LBB16_5:
	addi.n	a11, a3, 1
	s32i.n	a11, a9, 0
	movi.n	a9, 15
	bgeu	a9, a10, .LBB16_6
	j	.LBB16_8
.LBB16_6:
	movi	a9, 344
	mull	a9, a10, a9
	add.n	a5, a8, a9
	l32r	a8, .LCPI16_5
	add.n	a8, a5, a8
	movi.n	a7, 0
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI16_6
	add.n	a8, a5, a8
	movi.n	a9, 2
	s32i.n	a9, a8, 0
	l32r	a8, .LCPI16_7
	add.n	a8, a5, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI16_8
	add.n	a8, a5, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI16_9
	add.n	a8, a5, a8
	s16i	a4, a8, 0
	l32r	a8, .LCPI16_10
	add.n	a8, a5, a8
	movi.n	a2, 1
	s32i.n	a2, a8, 0
	l32r	a8, .LCPI16_11
	add.n	a8, a5, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI16_12
	add.n	a10, a5, a8
	movi	a12, 260
	l32r	a8, .LCPI16_13
	mov.n	a11, a7
	callx8	a8
	l32r	a8, .LCPI16_14
	add.n	a8, a5, a8
	s16i	a2, a8, 0
	l32r	a8, .LCPI16_15
	add.n	a9, a5, a8
	l32i.n	a8, a1, 0
	s16i	a8, a9, 0
	l32r	a8, .LCPI16_16
	add.n	a8, a5, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI16_17
	add.n	a8, a5, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI16_18
	add.n	a8, a5, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI16_19
	add.n	a8, a5, a8
	s32i.n	a3, a8, 0
	l32i.n	a8, a6, 0
	addi.n	a8, a8, 1
	s32i.n	a8, a6, 0
	retw.n
.LBB16_7:
	retw.n
.LBB16_8:
	movi.n	a11, 16
	l32r	a12, .LCPI16_3
	l32r	a8, .LCPI16_4
	callx8	a8
.Lfunc_end16:
	.size	wanted_symbols_play, .Lfunc_end16-wanted_symbols_play

	.literal_position
	.literal .LCPI17_0, 65535
	.section	.text.wanted_symbols_play,"ax",@progbits
	.section	.text.wanted_symbols_register,"ax",@progbits
	.global	wanted_symbols_register
	.p2align	2
	.type	wanted_symbols_register,@function
wanted_symbols_register:
	entry	a1, 32
	mov.n	a8, a2
	l32r	a9, .LCPI17_0
	and	a9, a3, a9
	movi.n	a2, 0
	beqz	a9, .LBB17_3
	addi.n	a9, a3, -1
	l32r	a10, .LCPI17_0
	and	a10, a9, a10
	movi	a11, 767
	bltu	a11, a10, .LBB17_3
	l32r	a10, .LCPI17_0
	and	a9, a9, a10
	movi.n	a10, 48
	mull	a9, a9, a10
	add.n	a8, a8, a9
	l32i.n	a9, a8, 4
	l32i.n	a10, a8, 0
	and	a9, a10, a9
	beqi	a9, -1, .LBB17_4
.LBB17_3:
	retw.n
.LBB17_4:
	movi.n	a9, 0
	s32i.n	a9, a8, 20
	s32i.n	a9, a8, 16
	s32i.n	a9, a8, 4
	s32i.n	a9, a8, 0
	s16i	a9, a8, 40
	movi.n	a2, 1
	retw.n
.Lfunc_end17:
	.size	wanted_symbols_register, .Lfunc_end17-wanted_symbols_register

	.literal_position
	.literal .LCPI18_0, 58368
	.literal .LCPI18_1, 65920
	.literal .LCPI18_2, 36868
	.literal .LCPI18_3, 36864
	.literal .LCPI18_4, 37192
	.literal .LCPI18_5, .Lanon.260888f27f1a08777b466ad23a17c2a5.24
	.literal .LCPI18_6, _RNvNtNtCsl0oeNk2RCTH_4core5slice5index16slice_index_fail
	.literal .LCPI18_7, 21504
	.literal .LCPI18_8, .Lanon.260888f27f1a08777b466ad23a17c2a5.23
	.literal .LCPI18_9, _RNvNtNtCsl0oeNk2RCTH_4core5slice5index16slice_index_fail
	.literal .LCPI18_10, 37176
	.literal .LCPI18_11, _RNvNtNtCsl0oeNk2RCTH_4core5slice5index16slice_index_fail
	.literal .LCPI18_12, .Lanon.260888f27f1a08777b466ad23a17c2a5.29
	.literal .LCPI18_13, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.section	.text.wanted_symbols_register,"ax",@progbits
	.section	.text.wanted_symbols_release,"ax",@progbits
	.global	wanted_symbols_release
	.p2align	2
	.type	wanted_symbols_release,@function
wanted_symbols_release:
	entry	a1, 64
	l32r	a8, .LCPI18_1
	add.n	a8, a2, a8
	l32i.n	a11, a8, 0
	movi.n	a8, 17
	movi.n	a15, 1
	bltu	a11, a8, .LBB18_1
	j	.LBB18_63
.LBB18_1:
	l32r	a8, .LCPI18_0
	add.n	a3, a2, a8
	movi	a8, 344
	s32i.n	a8, a1, 28
	mull	a6, a11, a8
	beqz	a11, .LBB18_30
	s32i.n	a11, a1, 4
	s32i.n	a15, a1, 8
	s32i.n	a6, a1, 0
	add.n	a8, a3, a6
	s32i.n	a8, a1, 24
	l32r	a15, .LCPI18_3
	l32r	a7, .LCPI18_0
	movi.n	a6, 0
	movi.n	a12, -1
	movi	a4, 336
	movi	a13, 328
	s32i.n	a3, a1, 20
	s32i.n	a12, a1, 16
	s32i.n	a13, a1, 12
	j	.LBB18_6
.LBB18_3:
	mov.n	a8, a6
.LBB18_4:
	l32i.n	a3, a1, 20
	l32i.n	a12, a1, 16
	l32i.n	a13, a1, 12
.LBB18_5:
	add.n	a15, a15, a4
	bnez	a8, .LBB18_35
.LBB18_6:
	bne	a15, a7, .LBB18_7
	j	.LBB18_60
.LBB18_7:
	add.n	a10, a2, a15
	l32i.n	a8, a10, 4
	l32i.n	a9, a10, 0
	and	a11, a9, a8
	mov.n	a9, a6
	beq	a11, a12, .LBB18_9
	mov.n	a9, a10
.LBB18_9:
	mov.n	a8, a6
	beqi	a11, -1, .LBB18_5
	add.n	a8, a10, a13
	l8ui	a11, a8, 0
	mov.n	a8, a6
	bnez	a11, .LBB18_5
	l32i	a13, a10, 312
	mov.n	a10, a3
	j	.LBB18_13
.LBB18_12:
	l32i.n	a8, a1, 28
	add.n	a10, a10, a8
	l32i.n	a8, a1, 24
	beq	a10, a8, .LBB18_29
.LBB18_13:
	l32i.n	a11, a10, 4
	l32i.n	a12, a10, 0
	and	a8, a12, a11
	beqi	a8, -1, .LBB18_12
	l32i	a8, a10, 328
	movi.n	a14, 64
	bgeu	a14, a8, .LBB18_15
	j	.LBB18_62
.LBB18_15:
	_slli	a8, a8, 2
	addi	a14, a10, 56
.LBB18_16:
	beqz	a8, .LBB18_18
	addi	a8, a8, -4
	addi.n	a3, a14, 4
	l32i.n	a5, a14, 0
	mov.n	a14, a3
	bne	a5, a13, .LBB18_16
	j	.LBB18_3
.LBB18_18:
	l32i	a14, a10, 312
	movi.n	a8, 1
	and	a14, a14, a8
	beqz	a14, .LBB18_20
	l32i	a14, a10, 316
	bne	a14, a13, .LBB18_20
	j	.LBB18_3
.LBB18_20:
	movi.n	a14, 0
	mov.n	a3, a8
	bltu	a8, a12, .LBB18_24
	mov.n	a3, a14
	beq	a11, a14, .LBB18_25
.LBB18_22:
	beq	a11, a14, .LBB18_26
.LBB18_23:
	mov.n	a3, a8
	bnez	a3, .LBB18_12
	j	.LBB18_27
.LBB18_24:
	bne	a11, a14, .LBB18_22
.LBB18_25:
	mov.n	a8, a14
	bne	a11, a14, .LBB18_23
.LBB18_26:
	bnez	a3, .LBB18_12
.LBB18_27:
	l32i.n	a8, a10, 48
	bne	a8, a13, .LBB18_12
	movi.n	a8, 0
	j	.LBB18_4
.LBB18_29:
	mov.n	a8, a9
	j	.LBB18_4
.LBB18_30:
	movi.n	a8, 0
	l32r	a9, .LCPI18_2
	l32r	a10, .LCPI18_3
	movi	a7, 336
	j	.LBB18_32
.LBB18_31:
	add.n	a8, a8, a7
	l32r	a12, .LCPI18_7
	bne	a8, a12, .LBB18_32
	j	.LBB18_68
.LBB18_32:
	add.n	a12, a2, a8
	add.n	a13, a12, a9
	l32i.n	a13, a13, 0
	add.n	a14, a12, a10
	l32i.n	a14, a14, 0
	and	a13, a14, a13
	beqi	a13, -1, .LBB18_31
	l32r	a13, .LCPI18_4
	add.n	a13, a12, a13
	l8ui	a13, a13, 0
	bnez	a13, .LBB18_31
	s32i.n	a6, a1, 0
	s32i.n	a11, a1, 4
	s32i.n	a15, a1, 8
	l32r	a8, .LCPI18_3
	add.n	a8, a12, a8
.LBB18_35:
	l32i	a14, a8, 312
	movi.n	a8, 0
	l32r	a9, .LCPI18_2
	l32r	a10, .LCPI18_3
	l32r	a11, .LCPI18_10
	movi	a12, 336
	mov.n	a13, a8
	j	.LBB18_37
.LBB18_36:
	add.n	a13, a13, a12
	l32r	a15, .LCPI18_7
	bne	a13, a15, .LBB18_37
	j	.LBB18_61
.LBB18_37:
	add.n	a15, a2, a13
	add.n	a7, a15, a9
	l32i.n	a7, a7, 0
	add.n	a6, a15, a10
	l32i.n	a6, a6, 0
	and	a7, a6, a7
	beqi	a7, -1, .LBB18_36
	add.n	a7, a15, a11
	l32i.n	a7, a7, 0
	bne	a7, a14, .LBB18_36
	l32r	a9, .LCPI18_2
	add.n	a9, a15, a9
	l32i.n	a9, a9, 0
	l32r	a10, .LCPI18_3
	add.n	a10, a15, a10
	l32i.n	a10, a10, 0
	and	a9, a10, a9
	bnei	a9, -1, .LBB18_40
	j	.LBB18_70
.LBB18_40:
	l32r	a9, .LCPI18_4
	add.n	a9, a15, a9
	l8ui	a9, a9, 0
	l32i.n	a10, a1, 4
	l32i.n	a11, a1, 0
	bnez	a9, .LBB18_61
	beqz	a10, .LBB18_59
	add.n	a8, a2, a11
	l32r	a9, .LCPI18_0
	add.n	a9, a8, a9
	movi.n	a13, 65
	movi.n	a10, 1
	movi.n	a8, 0
	j	.LBB18_44
.LBB18_43:
	l32i.n	a11, a1, 28
	add.n	a3, a3, a11
	beq	a3, a9, .LBB18_59
.LBB18_44:
	l32i.n	a11, a3, 4
	l32i.n	a12, a3, 0
	and	a7, a12, a11
	beqi	a7, -1, .LBB18_43
	l32i	a7, a3, 328
	bltu	a7, a13, .LBB18_46
	j	.LBB18_69
.LBB18_46:
	_slli	a7, a7, 2
	addi	a6, a3, 56
.LBB18_47:
	beqz	a7, .LBB18_49
	addi	a7, a7, -4
	addi.n	a5, a6, 4
	l32i.n	a4, a6, 0
	mov.n	a6, a5
	bne	a4, a14, .LBB18_47
	j	.LBB18_61
.LBB18_49:
	l32i	a7, a3, 312
	and	a7, a7, a10
	beqz	a7, .LBB18_51
	l32i	a7, a3, 316
	beq	a7, a14, .LBB18_61
.LBB18_51:
	mov.n	a7, a10
	bltu	a10, a12, .LBB18_55
	mov.n	a7, a8
	mov.n	a12, a10
	beq	a11, a8, .LBB18_56
.LBB18_53:
	beq	a11, a8, .LBB18_57
.LBB18_54:
	mov.n	a7, a12
	bnez	a7, .LBB18_43
	j	.LBB18_58
.LBB18_55:
	mov.n	a12, a10
	bne	a11, a8, .LBB18_53
.LBB18_56:
	mov.n	a12, a8
	bne	a11, a8, .LBB18_54
.LBB18_57:
	bnez	a7, .LBB18_43
.LBB18_58:
	l32i.n	a11, a3, 48
	bne	a11, a14, .LBB18_43
	j	.LBB18_61
.LBB18_59:
	l32r	a8, .LCPI18_2
	add.n	a8, a15, a8
	movi.n	a9, -1
	s32i.n	a9, a8, 0
	l32r	a8, .LCPI18_3
	add.n	a8, a15, a8
	s32i.n	a9, a8, 0
.LBB18_60:
	l32i.n	a8, a1, 8
.LBB18_61:
	mov.n	a2, a8
	retw.n
.LBB18_62:
	movi.n	a10, 0
	movi.n	a12, 64
	l32r	a13, .LCPI18_8
	l32r	a9, .LCPI18_9
	mov.n	a11, a8
	callx8	a9
.LBB18_63:
	movi.n	a8, 0
	l32r	a9, .LCPI18_2
	l32r	a10, .LCPI18_3
	movi	a7, 336
	j	.LBB18_65
.LBB18_64:
	add.n	a8, a8, a7
	l32r	a12, .LCPI18_7
	beq	a8, a12, .LBB18_68
.LBB18_65:
	add.n	a12, a2, a8
	add.n	a13, a12, a9
	l32i.n	a13, a13, 0
	add.n	a14, a12, a10
	l32i.n	a14, a14, 0
	and	a13, a14, a13
	beqi	a13, -1, .LBB18_64
	l32r	a13, .LCPI18_4
	add.n	a12, a12, a13
	l8ui	a12, a12, 0
	bnez	a12, .LBB18_64
	movi.n	a10, 0
	movi.n	a12, 16
	l32r	a13, .LCPI18_5
	l32r	a8, .LCPI18_6
	callx8	a8
.LBB18_68:
	mov.n	a8, a15
	mov.n	a2, a8
	retw.n
.LBB18_69:
	movi.n	a10, 0
	movi.n	a12, 64
	l32r	a13, .LCPI18_8
	l32r	a8, .LCPI18_11
	mov.n	a11, a7
	callx8	a8
.LBB18_70:
	l32r	a10, .LCPI18_12
	l32r	a8, .LCPI18_13
	callx8	a8
.Lfunc_end18:
	.size	wanted_symbols_release, .Lfunc_end18-wanted_symbols_release

	.literal_position
	.literal .LCPI19_0, 2147483647
	.literal .LCPI19_1, 1048575
	.literal .LCPI19_2, 2146435072
	.literal .LCPI19_3, -1048576
	.literal .LCPI19_4, 2145386496
	.literal .LCPI19_5, 65535
	.literal .LCPI19_6, 65920
	.literal .LCPI19_7, 65924
	.literal .LCPI19_8, .Lanon.260888f27f1a08777b466ad23a17c2a5.26
	.literal .LCPI19_9, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI19_10, 58380
	.literal .LCPI19_11, 58376
	.literal .LCPI19_12, 58372
	.literal .LCPI19_13, 58368
	.literal .LCPI19_14, 58424
	.literal .LCPI19_15, memset
	.literal .LCPI19_16, 58710
	.literal .LCPI19_17, 58708
	.literal .LCPI19_18, 58704
	.literal .LCPI19_19, 58700
	.literal .LCPI19_20, 58696
	.literal .LCPI19_21, 58692
	.section	.text.wanted_symbols_release,"ax",@progbits
	.section	.text.wanted_symbols_update,"ax",@progbits
	.global	wanted_symbols_update
	.p2align	2
	.type	wanted_symbols_update,@function
wanted_symbols_update:
	entry	a1, 48
	mov.n	a8, a2
	movi.n	a9, 1
	movi.n	a2, 0
	mov.n	a11, a9
	beq	a4, a2, .LBB19_2
	mov.n	a11, a2
.LBB19_2:
	l32r	a10, .LCPI19_0
	and	a10, a5, a10
	sub	a12, a10, a11
	l32r	a14, .LCPI19_1
	mov.n	a15, a9
	bltu	a12, a14, .LBB19_6
	mov.n	a15, a2
	mov.n	a11, a9
	beq	a4, a2, .LBB19_7
.LBB19_4:
	mov.n	a13, a11
	beq	a12, a14, .LBB19_8
.LBB19_5:
	mov.n	a13, a15
	mov.n	a12, a9
	bge	a5, a2, .LBB19_9
	j	.LBB19_10
.LBB19_6:
	mov.n	a11, a9
	bne	a4, a2, .LBB19_4
.LBB19_7:
	mov.n	a11, a2
	mov.n	a13, a11
	bne	a12, a14, .LBB19_5
.LBB19_8:
	mov.n	a12, a9
	blt	a5, a2, .LBB19_10
.LBB19_9:
	mov.n	a12, a2
.LBB19_10:
	l32r	a14, .LCPI19_2
	xor	a15, a10, a14
	or	a7, a4, a15
	mov.n	a15, a9
	bne	a7, a2, .LBB19_11
	j	.LBB19_24
.LBB19_11:
	mov.n	a15, a2
	and	a7, a13, a12
	mov.n	a13, a9
	blt	a14, a10, .LBB19_12
	j	.LBB19_25
.LBB19_12:
	or	a15, a7, a15
	beq	a10, a14, .LBB19_14
.LBB19_13:
	mov.n	a11, a13
.LBB19_14:
	or	a11, a15, a11
	l32r	a13, .LCPI19_3
	add.n	a10, a10, a13
	l32r	a13, .LCPI19_4
	bltu	a10, a13, .LBB19_16
	mov.n	a9, a2
.LBB19_16:
	and	a9, a9, a12
	or	a9, a11, a9
	bnez	a9, .LBB19_26
	l32r	a9, .LCPI19_5
	and	a9, a3, a9
	beqz	a9, .LBB19_26
	addi.n	a9, a3, -1
	l32r	a10, .LCPI19_5
	and	a10, a9, a10
	movi	a11, 767
	bgeu	a11, a10, .LBB19_19
	j	.LBB19_26
.LBB19_19:
	l32r	a10, .LCPI19_5
	and	a9, a9, a10
	movi.n	a10, 48
	mull	a9, a9, a10
	add.n	a9, a8, a9
	l32i.n	a10, a9, 4
	l32i.n	a9, a9, 0
	and	a9, a9, a10
	bnei	a9, -1, .LBB19_20
	j	.LBB19_26
.LBB19_20:
	l32r	a9, .LCPI19_6
	add.n	a11, a8, a9
	l32i.n	a10, a11, 0
	bnei	a10, 16, .LBB19_21
	j	.LBB19_26
.LBB19_21:
	l32r	a9, .LCPI19_7
	add.n	a9, a8, a9
	l32i.n	a7, a9, 0
	bnei	a7, -1, .LBB19_22
	j	.LBB19_26
.LBB19_22:
	s32i.n	a11, a1, 0
	addi.n	a11, a7, 1
	s32i.n	a11, a9, 0
	movi.n	a9, 15
	bgeu	a9, a10, .LBB19_23
	j	.LBB19_27
.LBB19_23:
	movi	a9, 344
	mull	a9, a10, a9
	add.n	a6, a8, a9
	l32r	a8, .LCPI19_10
	add.n	a8, a6, a8
	s32i.n	a5, a8, 0
	l32r	a8, .LCPI19_11
	add.n	a8, a6, a8
	s32i.n	a4, a8, 0
	l32r	a8, .LCPI19_12
	add.n	a8, a6, a8
	movi.n	a5, 0
	s32i.n	a5, a8, 0
	l32r	a8, .LCPI19_13
	add.n	a8, a6, a8
	movi.n	a9, 3
	s32i.n	a9, a8, 0
	l32r	a8, .LCPI19_14
	add.n	a10, a6, a8
	movi	a12, 260
	l32r	a8, .LCPI19_15
	mov.n	a11, a5
	callx8	a8
	l32r	a8, .LCPI19_16
	add.n	a8, a6, a8
	movi.n	a2, 1
	s16i	a2, a8, 0
	l32r	a8, .LCPI19_17
	add.n	a8, a6, a8
	s16i	a3, a8, 0
	l32r	a8, .LCPI19_18
	add.n	a8, a6, a8
	s32i.n	a5, a8, 0
	l32r	a8, .LCPI19_19
	add.n	a8, a6, a8
	s32i.n	a5, a8, 0
	l32r	a8, .LCPI19_20
	add.n	a8, a6, a8
	s32i.n	a5, a8, 0
	l32r	a8, .LCPI19_21
	add.n	a8, a6, a8
	s32i.n	a7, a8, 0
	l32i.n	a9, a1, 0
	l32i.n	a8, a9, 0
	addi.n	a8, a8, 1
	s32i.n	a8, a9, 0
	mov.n	a3, a7
	retw.n
.LBB19_24:
	and	a7, a13, a12
	mov.n	a13, a9
	bge	a14, a10, .LBB19_25
	j	.LBB19_12
.LBB19_25:
	mov.n	a13, a2
	or	a15, a7, a15
	beq	a10, a14, .LBB19_28
	j	.LBB19_13
.LBB19_28:
	j	.LBB19_14
.LBB19_26:
	mov.n	a3, a7
	retw.n
.LBB19_27:
	movi.n	a11, 16
	l32r	a12, .LCPI19_8
	l32r	a8, .LCPI19_9
	callx8	a8
.Lfunc_end19:
	.size	wanted_symbols_update, .Lfunc_end19-wanted_symbols_update

	.type	.Lanon.260888f27f1a08777b466ad23a17c2a5.0,@object
	.section	.rodata.str1.1,"aMS",@progbits,1
.Lanon.260888f27f1a08777b466ad23a17c2a5.0:
	.asciz	"/Users/xyz/Documents/Codex/2026-11-26/i-want-to-make-a-simulator/outputs/wanted-round/src/tile_animation.rs"
	.size	.Lanon.260888f27f1a08777b466ad23a17c2a5.0, 108

	.type	.Lanon.260888f27f1a08777b466ad23a17c2a5.1,@object
	.section	.rodata..Lanon.260888f27f1a08777b466ad23a17c2a5.1,"a",@progbits
	.p2align	2, 0x0
.Lanon.260888f27f1a08777b466ad23a17c2a5.1:
	.word	.Lanon.260888f27f1a08777b466ad23a17c2a5.0
	.asciz	"k\000\000\000\242\001\000\000\033\000\000"
	.size	.Lanon.260888f27f1a08777b466ad23a17c2a5.1, 16

	.type	.Lanon.260888f27f1a08777b466ad23a17c2a5.2,@object
	.section	.rodata..Lanon.260888f27f1a08777b466ad23a17c2a5.2,"a",@progbits
	.p2align	2, 0x0
.Lanon.260888f27f1a08777b466ad23a17c2a5.2:
	.word	.Lanon.260888f27f1a08777b466ad23a17c2a5.0
	.asciz	"k\000\000\000\257\001\000\000+\000\000"
	.size	.Lanon.260888f27f1a08777b466ad23a17c2a5.2, 16

	.type	.Lanon.260888f27f1a08777b466ad23a17c2a5.3,@object
	.section	.rodata..Lanon.260888f27f1a08777b466ad23a17c2a5.3,"a",@progbits
	.p2align	2, 0x0
.Lanon.260888f27f1a08777b466ad23a17c2a5.3:
	.word	.Lanon.260888f27f1a08777b466ad23a17c2a5.0
	.asciz	"k\000\000\000\031\001\000\000\t\000\000"
	.size	.Lanon.260888f27f1a08777b466ad23a17c2a5.3, 16

	.type	.Lanon.260888f27f1a08777b466ad23a17c2a5.4,@object
	.section	.rodata.str1.1,"aMS",@progbits,1
.Lanon.260888f27f1a08777b466ad23a17c2a5.4:
	.asciz	"/Users/xyz/Documents/Codex/2026-11-26/i-want-to-make-a-simulator/outputs/wanted-round/src/symbol_animation.rs"
	.size	.Lanon.260888f27f1a08777b466ad23a17c2a5.4, 110

	.type	.Lanon.260888f27f1a08777b466ad23a17c2a5.5,@object
	.section	.rodata..Lanon.260888f27f1a08777b466ad23a17c2a5.5,"a",@progbits
	.p2align	2, 0x0
.Lanon.260888f27f1a08777b466ad23a17c2a5.5:
	.word	.Lanon.260888f27f1a08777b466ad23a17c2a5.4
	.asciz	"m\000\000\000H\002\000\000\031\000\000"
	.size	.Lanon.260888f27f1a08777b466ad23a17c2a5.5, 16

	.type	.Lanon.260888f27f1a08777b466ad23a17c2a5.6,@object
	.section	.rodata..Lanon.260888f27f1a08777b466ad23a17c2a5.6,"a",@progbits
	.p2align	2, 0x0
.Lanon.260888f27f1a08777b466ad23a17c2a5.6:
	.word	.Lanon.260888f27f1a08777b466ad23a17c2a5.4
	.asciz	"m\000\000\000H\002\000\000(\000\000"
	.size	.Lanon.260888f27f1a08777b466ad23a17c2a5.6, 16

	.type	.Lanon.260888f27f1a08777b466ad23a17c2a5.7,@object
	.section	.rodata..Lanon.260888f27f1a08777b466ad23a17c2a5.7,"a",@progbits
	.p2align	2, 0x0
.Lanon.260888f27f1a08777b466ad23a17c2a5.7:
	.word	.Lanon.260888f27f1a08777b466ad23a17c2a5.4
	.asciz	"m\000\000\000X\002\000\0009\000\000"
	.size	.Lanon.260888f27f1a08777b466ad23a17c2a5.7, 16

	.type	.Lanon.260888f27f1a08777b466ad23a17c2a5.8,@object
	.section	.rodata..Lanon.260888f27f1a08777b466ad23a17c2a5.8,"a",@progbits
	.p2align	2, 0x0
.Lanon.260888f27f1a08777b466ad23a17c2a5.8:
	.word	.Lanon.260888f27f1a08777b466ad23a17c2a5.4
	.asciz	"m\000\000\000h\002\000\0006\000\000"
	.size	.Lanon.260888f27f1a08777b466ad23a17c2a5.8, 16

	.type	.Lanon.260888f27f1a08777b466ad23a17c2a5.9,@object
	.section	.rodata..Lanon.260888f27f1a08777b466ad23a17c2a5.9,"a",@progbits
	.p2align	2, 0x0
.Lanon.260888f27f1a08777b466ad23a17c2a5.9:
	.word	.Lanon.260888f27f1a08777b466ad23a17c2a5.4
	.asciz	"m\000\000\000k\002\000\000(\000\000"
	.size	.Lanon.260888f27f1a08777b466ad23a17c2a5.9, 16

	.type	.Lanon.260888f27f1a08777b466ad23a17c2a5.10,@object
	.section	.rodata..Lanon.260888f27f1a08777b466ad23a17c2a5.10,"a",@progbits
	.p2align	2, 0x0
.Lanon.260888f27f1a08777b466ad23a17c2a5.10:
	.word	.Lanon.260888f27f1a08777b466ad23a17c2a5.4
	.asciz	"m\000\000\000o\002\000\000:\000\000"
	.size	.Lanon.260888f27f1a08777b466ad23a17c2a5.10, 16

	.type	.Lanon.260888f27f1a08777b466ad23a17c2a5.11,@object
	.section	.rodata..Lanon.260888f27f1a08777b466ad23a17c2a5.11,"a",@progbits
	.p2align	2, 0x0
.Lanon.260888f27f1a08777b466ad23a17c2a5.11:
	.word	.Lanon.260888f27f1a08777b466ad23a17c2a5.4
	.asciz	"m\000\000\000\254\002\000\000B\000\000"
	.size	.Lanon.260888f27f1a08777b466ad23a17c2a5.11, 16

	.type	.Lanon.260888f27f1a08777b466ad23a17c2a5.12,@object
	.section	.rodata..Lanon.260888f27f1a08777b466ad23a17c2a5.12,"a",@progbits
	.p2align	2, 0x0
.Lanon.260888f27f1a08777b466ad23a17c2a5.12:
	.word	.Lanon.260888f27f1a08777b466ad23a17c2a5.4
	.asciz	"m\000\000\000\266\002\000\000>\000\000"
	.size	.Lanon.260888f27f1a08777b466ad23a17c2a5.12, 16

	.type	.Lanon.260888f27f1a08777b466ad23a17c2a5.13,@object
	.section	.rodata..Lanon.260888f27f1a08777b466ad23a17c2a5.13,"a",@progbits
	.p2align	2, 0x0
.Lanon.260888f27f1a08777b466ad23a17c2a5.13:
	.word	.Lanon.260888f27f1a08777b466ad23a17c2a5.4
	.asciz	"m\000\000\000\304\002\000\000%\000\000"
	.size	.Lanon.260888f27f1a08777b466ad23a17c2a5.13, 16

	.type	.Lanon.260888f27f1a08777b466ad23a17c2a5.14,@object
	.section	.rodata..Lanon.260888f27f1a08777b466ad23a17c2a5.14,"a",@progbits
	.p2align	2, 0x0
.Lanon.260888f27f1a08777b466ad23a17c2a5.14:
	.word	.Lanon.260888f27f1a08777b466ad23a17c2a5.4
	.asciz	"m\000\000\000\307\002\000\000>\000\000"
	.size	.Lanon.260888f27f1a08777b466ad23a17c2a5.14, 16

	.type	.Lanon.260888f27f1a08777b466ad23a17c2a5.15,@object
	.section	.rodata..Lanon.260888f27f1a08777b466ad23a17c2a5.15,"a",@progbits
.Lanon.260888f27f1a08777b466ad23a17c2a5.15:
	.ascii	"internal error: entered unreachable code"
	.size	.Lanon.260888f27f1a08777b466ad23a17c2a5.15, 40

	.type	.Lanon.260888f27f1a08777b466ad23a17c2a5.16,@object
	.section	.rodata..Lanon.260888f27f1a08777b466ad23a17c2a5.16,"a",@progbits
	.p2align	2, 0x0
.Lanon.260888f27f1a08777b466ad23a17c2a5.16:
	.word	.Lanon.260888f27f1a08777b466ad23a17c2a5.4
	.asciz	"m\000\000\000\330\002\000\000&\000\000"
	.size	.Lanon.260888f27f1a08777b466ad23a17c2a5.16, 16

	.type	.Lanon.260888f27f1a08777b466ad23a17c2a5.17,@object
	.section	.rodata..Lanon.260888f27f1a08777b466ad23a17c2a5.17,"a",@progbits
	.p2align	2, 0x0
.Lanon.260888f27f1a08777b466ad23a17c2a5.17:
	.word	.Lanon.260888f27f1a08777b466ad23a17c2a5.4
	.asciz	"m\000\000\000\200\002\000\000M\000\000"
	.size	.Lanon.260888f27f1a08777b466ad23a17c2a5.17, 16

	.type	.Lanon.260888f27f1a08777b466ad23a17c2a5.18,@object
	.section	.rodata..Lanon.260888f27f1a08777b466ad23a17c2a5.18,"a",@progbits
	.p2align	2, 0x0
.Lanon.260888f27f1a08777b466ad23a17c2a5.18:
	.word	.Lanon.260888f27f1a08777b466ad23a17c2a5.4
	.asciz	"m\000\000\000 \002\000\000*\000\000"
	.size	.Lanon.260888f27f1a08777b466ad23a17c2a5.18, 16

	.type	.Lanon.260888f27f1a08777b466ad23a17c2a5.19,@object
	.section	.rodata..Lanon.260888f27f1a08777b466ad23a17c2a5.19,"a",@progbits
	.p2align	2, 0x0
.Lanon.260888f27f1a08777b466ad23a17c2a5.19:
	.word	.Lanon.260888f27f1a08777b466ad23a17c2a5.4
	.asciz	"m\000\000\0002\002\000\000\r\000\000"
	.size	.Lanon.260888f27f1a08777b466ad23a17c2a5.19, 16

	.type	.Lanon.260888f27f1a08777b466ad23a17c2a5.20,@object
	.section	.rodata..Lanon.260888f27f1a08777b466ad23a17c2a5.20,"a",@progbits
	.p2align	2, 0x0
.Lanon.260888f27f1a08777b466ad23a17c2a5.20:
	.word	.Lanon.260888f27f1a08777b466ad23a17c2a5.4
	.asciz	"m\000\000\0006\002\000\000%\000\000"
	.size	.Lanon.260888f27f1a08777b466ad23a17c2a5.20, 16

	.type	.Lanon.260888f27f1a08777b466ad23a17c2a5.21,@object
	.section	.rodata..Lanon.260888f27f1a08777b466ad23a17c2a5.21,"a",@progbits
	.p2align	2, 0x0
.Lanon.260888f27f1a08777b466ad23a17c2a5.21:
	.word	.Lanon.260888f27f1a08777b466ad23a17c2a5.4
	.asciz	"m\000\000\000\306\001\000\0004\000\000"
	.size	.Lanon.260888f27f1a08777b466ad23a17c2a5.21, 16

	.type	.Lanon.260888f27f1a08777b466ad23a17c2a5.22,@object
	.section	.rodata..Lanon.260888f27f1a08777b466ad23a17c2a5.22,"a",@progbits
	.p2align	2, 0x0
.Lanon.260888f27f1a08777b466ad23a17c2a5.22:
	.word	.Lanon.260888f27f1a08777b466ad23a17c2a5.4
	.asciz	"m\000\000\000\376\001\000\000*\000\000"
	.size	.Lanon.260888f27f1a08777b466ad23a17c2a5.22, 16

	.type	.Lanon.260888f27f1a08777b466ad23a17c2a5.23,@object
	.section	.rodata..Lanon.260888f27f1a08777b466ad23a17c2a5.23,"a",@progbits
	.p2align	2, 0x0
.Lanon.260888f27f1a08777b466ad23a17c2a5.23:
	.word	.Lanon.260888f27f1a08777b466ad23a17c2a5.4
	.asciz	"m\000\000\000W\003\000\000\022\000\000"
	.size	.Lanon.260888f27f1a08777b466ad23a17c2a5.23, 16

	.type	.Lanon.260888f27f1a08777b466ad23a17c2a5.24,@object
	.section	.rodata..Lanon.260888f27f1a08777b466ad23a17c2a5.24,"a",@progbits
	.p2align	2, 0x0
.Lanon.260888f27f1a08777b466ad23a17c2a5.24:
	.word	.Lanon.260888f27f1a08777b466ad23a17c2a5.4
	.asciz	"m\000\000\000V\003\000\000\023\000\000"
	.size	.Lanon.260888f27f1a08777b466ad23a17c2a5.24, 16

	.type	.Lanon.260888f27f1a08777b466ad23a17c2a5.25,@object
	.section	.rodata..Lanon.260888f27f1a08777b466ad23a17c2a5.25,"a",@progbits
	.p2align	2, 0x0
.Lanon.260888f27f1a08777b466ad23a17c2a5.25:
	.word	.Lanon.260888f27f1a08777b466ad23a17c2a5.4
	.asciz	"m\000\000\000|\001\000\000\033\000\000"
	.size	.Lanon.260888f27f1a08777b466ad23a17c2a5.25, 16

	.type	.Lanon.260888f27f1a08777b466ad23a17c2a5.26,@object
	.section	.rodata..Lanon.260888f27f1a08777b466ad23a17c2a5.26,"a",@progbits
	.p2align	2, 0x0
.Lanon.260888f27f1a08777b466ad23a17c2a5.26:
	.word	.Lanon.260888f27f1a08777b466ad23a17c2a5.4
	.asciz	"m\000\000\000K\001\000\000\t\000\000"
	.size	.Lanon.260888f27f1a08777b466ad23a17c2a5.26, 16

	.type	.Lanon.260888f27f1a08777b466ad23a17c2a5.27,@object
	.section	.rodata..Lanon.260888f27f1a08777b466ad23a17c2a5.27,"a",@progbits
	.p2align	2, 0x0
.Lanon.260888f27f1a08777b466ad23a17c2a5.27:
	.word	.Lanon.260888f27f1a08777b466ad23a17c2a5.4
	.asciz	"m\000\000\000:\001\000\000\f\000\000"
	.size	.Lanon.260888f27f1a08777b466ad23a17c2a5.27, 16

	.type	.Lanon.260888f27f1a08777b466ad23a17c2a5.28,@object
	.section	.rodata..Lanon.260888f27f1a08777b466ad23a17c2a5.28,"a",@progbits
	.p2align	2, 0x0
.Lanon.260888f27f1a08777b466ad23a17c2a5.28:
	.word	.Lanon.260888f27f1a08777b466ad23a17c2a5.4
	.asciz	"m\000\000\0007\001\000\000\r\000\000"
	.size	.Lanon.260888f27f1a08777b466ad23a17c2a5.28, 16

	.type	.Lanon.260888f27f1a08777b466ad23a17c2a5.29,@object
	.section	.rodata..Lanon.260888f27f1a08777b466ad23a17c2a5.29,"a",@progbits
	.p2align	2, 0x0
.Lanon.260888f27f1a08777b466ad23a17c2a5.29:
	.word	.Lanon.260888f27f1a08777b466ad23a17c2a5.4
	.asciz	"m\000\000\000^\003\000\000*\000\000"
	.size	.Lanon.260888f27f1a08777b466ad23a17c2a5.29, 16

	.ident	"rustc version 1.97.0-nightly (8ea53bcd7 2026-07-08) (1.97.0.0)"
	.section	".note.GNU-stack","",@progbits
