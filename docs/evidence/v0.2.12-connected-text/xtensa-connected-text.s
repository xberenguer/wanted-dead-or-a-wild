	.file	"wanted_text_xtensa_check.2a49fa0d379f07e7-cgu.0"
	.literal_position
	.literal .LCPI0_0, 2147483647
	.literal .LCPI0_1, 1048575
	.literal .LCPI0_2, 2146435072
	.literal .LCPI0_3, -1048576
	.literal .LCPI0_4, 2145386496
	.literal .LCPI0_5, 65535
	.literal .LCPI0_6, .Lanon.294733439e590bdc01191c1e643d7d20.11
	.literal .LCPI0_7, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.text
	.section	.text._RNvMs1_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation6timersINtB5_9TimerPoolKj40_E8scheduleCs3D6oIsrT79z_24wanted_text_xtensa_check,"ax",@progbits
	.p2align	2
	.type	_RNvMs1_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation6timersINtB5_9TimerPoolKj40_E8scheduleCs3D6oIsrT79z_24wanted_text_xtensa_check,@function
_RNvMs1_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation6timersINtB5_9TimerPoolKj40_E8scheduleCs3D6oIsrT79z_24wanted_text_xtensa_check:
	entry	a1, 32
	movi.n	a8, 1
	movi.n	a9, 0
	mov.n	a11, a8
	beq	a4, a9, .LBB0_2
	mov.n	a11, a9
.LBB0_2:
	l32r	a10, .LCPI0_0
	and	a10, a5, a10
	sub	a12, a10, a11
	l32r	a14, .LCPI0_1
	mov.n	a15, a8
	bgeu	a12, a14, .LBB0_15
	mov.n	a11, a8
	beq	a4, a9, .LBB0_16
.LBB0_4:
	mov.n	a13, a11
	bne	a12, a14, .LBB0_17
.LBB0_5:
	mov.n	a12, a8
	blt	a5, a9, .LBB0_7
.LBB0_6:
	mov.n	a12, a9
.LBB0_7:
	l32r	a14, .LCPI0_2
	xor	a15, a10, a14
	or	a7, a4, a15
	mov.n	a15, a8
	bne	a7, a9, .LBB0_18
	and	a7, a13, a12
	mov.n	a13, a8
	bge	a14, a10, .LBB0_19
.LBB0_9:
	or	a15, a7, a15
	beq	a10, a14, .LBB0_11
.LBB0_10:
	mov.n	a11, a13
.LBB0_11:
	or	a11, a15, a11
	l32r	a13, .LCPI0_3
	add.n	a13, a10, a13
	l32r	a14, .LCPI0_4
	mov.n	a10, a8
	bltu	a13, a14, .LBB0_13
	mov.n	a10, a9
.LBB0_13:
	and	a9, a10, a12
	or	a9, a11, a9
	beqz	a9, .LBB0_20
	mov.n	a2, a8
	retw.n
.LBB0_15:
	mov.n	a15, a9
	mov.n	a11, a8
	bne	a4, a9, .LBB0_4
.LBB0_16:
	mov.n	a11, a9
	mov.n	a13, a11
	beq	a12, a14, .LBB0_5
.LBB0_17:
	mov.n	a13, a15
	mov.n	a12, a8
	bge	a5, a9, .LBB0_6
	j	.LBB0_7
.LBB0_18:
	mov.n	a15, a9
	and	a7, a13, a12
	mov.n	a13, a8
	blt	a14, a10, .LBB0_9
.LBB0_19:
	mov.n	a13, a9
	or	a15, a7, a15
	bne	a10, a14, .LBB0_10
	j	.LBB0_11
.LBB0_20:
	l8ui	a8, a2, 14
	beqi	a8, 1, .LBB0_21
	j	.LBB0_85
.LBB0_21:
	l8ui	a8, a2, 30
	beqi	a8, 1, .LBB0_22
	j	.LBB0_86
.LBB0_22:
	l8ui	a8, a2, 46
	beqi	a8, 1, .LBB0_23
	j	.LBB0_87
.LBB0_23:
	l8ui	a8, a2, 62
	beqi	a8, 1, .LBB0_24
	j	.LBB0_88
.LBB0_24:
	l8ui	a8, a2, 78
	beqi	a8, 1, .LBB0_25
	j	.LBB0_89
.LBB0_25:
	l8ui	a8, a2, 94
	beqi	a8, 1, .LBB0_26
	j	.LBB0_90
.LBB0_26:
	l8ui	a8, a2, 110
	beqi	a8, 1, .LBB0_27
	j	.LBB0_91
.LBB0_27:
	l8ui	a8, a2, 126
	beqi	a8, 1, .LBB0_28
	j	.LBB0_92
.LBB0_28:
	l8ui	a8, a2, 142
	beqi	a8, 1, .LBB0_29
	j	.LBB0_93
.LBB0_29:
	l8ui	a8, a2, 158
	beqi	a8, 1, .LBB0_30
	j	.LBB0_94
.LBB0_30:
	l8ui	a8, a2, 174
	beqi	a8, 1, .LBB0_31
	j	.LBB0_95
.LBB0_31:
	l8ui	a8, a2, 190
	beqi	a8, 1, .LBB0_32
	j	.LBB0_96
.LBB0_32:
	l8ui	a8, a2, 206
	beqi	a8, 1, .LBB0_33
	j	.LBB0_97
.LBB0_33:
	l8ui	a8, a2, 222
	beqi	a8, 1, .LBB0_34
	j	.LBB0_98
.LBB0_34:
	l8ui	a8, a2, 238
	beqi	a8, 1, .LBB0_35
	j	.LBB0_99
.LBB0_35:
	l8ui	a8, a2, 254
	beqi	a8, 1, .LBB0_36
	j	.LBB0_100
.LBB0_36:
	movi	a8, 270
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_37
	j	.LBB0_101
.LBB0_37:
	movi	a8, 286
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_38
	j	.LBB0_102
.LBB0_38:
	movi	a8, 302
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_39
	j	.LBB0_103
.LBB0_39:
	movi	a8, 318
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_40
	j	.LBB0_104
.LBB0_40:
	movi	a8, 334
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_41
	j	.LBB0_105
.LBB0_41:
	movi	a8, 350
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_42
	j	.LBB0_106
.LBB0_42:
	movi	a8, 366
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_43
	j	.LBB0_107
.LBB0_43:
	movi	a8, 382
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_44
	j	.LBB0_108
.LBB0_44:
	movi	a8, 398
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_45
	j	.LBB0_109
.LBB0_45:
	movi	a8, 414
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_46
	j	.LBB0_110
.LBB0_46:
	movi	a8, 430
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_47
	j	.LBB0_111
.LBB0_47:
	movi	a8, 446
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_48
	j	.LBB0_112
.LBB0_48:
	movi	a8, 462
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_49
	j	.LBB0_113
.LBB0_49:
	movi	a8, 478
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_50
	j	.LBB0_114
.LBB0_50:
	movi	a8, 494
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_51
	j	.LBB0_115
.LBB0_51:
	movi	a8, 510
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_52
	j	.LBB0_116
.LBB0_52:
	movi	a8, 526
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_53
	j	.LBB0_117
.LBB0_53:
	movi	a8, 542
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_54
	j	.LBB0_118
.LBB0_54:
	movi	a8, 558
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_55
	j	.LBB0_119
.LBB0_55:
	movi	a8, 574
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_56
	j	.LBB0_120
.LBB0_56:
	movi	a8, 590
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_57
	j	.LBB0_121
.LBB0_57:
	movi	a8, 606
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_58
	j	.LBB0_122
.LBB0_58:
	movi	a8, 622
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_59
	j	.LBB0_123
.LBB0_59:
	movi	a8, 638
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_60
	j	.LBB0_124
.LBB0_60:
	movi	a8, 654
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_61
	j	.LBB0_125
.LBB0_61:
	movi	a8, 670
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_62
	j	.LBB0_126
.LBB0_62:
	movi	a8, 686
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_63
	j	.LBB0_127
.LBB0_63:
	movi	a8, 702
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_64
	j	.LBB0_128
.LBB0_64:
	movi	a8, 718
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_65
	j	.LBB0_129
.LBB0_65:
	movi	a8, 734
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_66
	j	.LBB0_130
.LBB0_66:
	movi	a8, 750
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_67
	j	.LBB0_131
.LBB0_67:
	movi	a8, 766
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_68
	j	.LBB0_132
.LBB0_68:
	movi	a8, 782
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_69
	j	.LBB0_133
.LBB0_69:
	movi	a8, 798
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_70
	j	.LBB0_134
.LBB0_70:
	movi	a8, 814
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_71
	j	.LBB0_135
.LBB0_71:
	movi	a8, 830
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_72
	j	.LBB0_136
.LBB0_72:
	movi	a8, 846
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_73
	j	.LBB0_137
.LBB0_73:
	movi	a8, 862
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_74
	j	.LBB0_138
.LBB0_74:
	movi	a8, 878
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_75
	j	.LBB0_139
.LBB0_75:
	movi	a8, 894
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_76
	j	.LBB0_140
.LBB0_76:
	movi	a8, 910
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_77
	j	.LBB0_141
.LBB0_77:
	movi	a8, 926
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_78
	j	.LBB0_142
.LBB0_78:
	movi	a8, 942
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_79
	j	.LBB0_143
.LBB0_79:
	movi	a8, 958
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_80
	j	.LBB0_144
.LBB0_80:
	movi	a8, 974
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_81
	j	.LBB0_145
.LBB0_81:
	movi	a8, 990
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_82
	j	.LBB0_146
.LBB0_82:
	movi	a8, 1006
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB0_83
	j	.LBB0_147
.LBB0_83:
	movi	a8, 1022
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	beqz	a8, .LBB0_148
	movi.n	a8, 3
	mov.n	a2, a8
	retw.n
.LBB0_85:
	movi.n	a9, 0
	j	.LBB0_149
.LBB0_86:
	movi.n	a9, 1
	j	.LBB0_149
.LBB0_87:
	movi.n	a9, 2
	j	.LBB0_149
.LBB0_88:
	movi.n	a9, 3
	j	.LBB0_149
.LBB0_89:
	movi.n	a9, 4
	j	.LBB0_149
.LBB0_90:
	movi.n	a9, 5
	j	.LBB0_149
.LBB0_91:
	movi.n	a9, 6
	j	.LBB0_149
.LBB0_92:
	movi.n	a9, 7
	j	.LBB0_149
.LBB0_93:
	movi.n	a9, 8
	j	.LBB0_149
.LBB0_94:
	movi.n	a9, 9
	j	.LBB0_149
.LBB0_95:
	movi.n	a9, 10
	j	.LBB0_149
.LBB0_96:
	movi.n	a9, 11
	j	.LBB0_149
.LBB0_97:
	movi.n	a9, 12
	j	.LBB0_149
.LBB0_98:
	movi.n	a9, 13
	j	.LBB0_149
.LBB0_99:
	movi.n	a9, 14
	j	.LBB0_149
.LBB0_100:
	movi.n	a9, 15
	j	.LBB0_149
.LBB0_101:
	movi.n	a9, 16
	j	.LBB0_149
.LBB0_102:
	movi.n	a9, 17
	j	.LBB0_149
.LBB0_103:
	movi.n	a9, 18
	j	.LBB0_149
.LBB0_104:
	movi.n	a9, 19
	j	.LBB0_149
.LBB0_105:
	movi.n	a9, 20
	j	.LBB0_149
.LBB0_106:
	movi.n	a9, 21
	j	.LBB0_149
.LBB0_107:
	movi.n	a9, 22
	j	.LBB0_149
.LBB0_108:
	movi.n	a9, 23
	j	.LBB0_149
.LBB0_109:
	movi.n	a9, 24
	j	.LBB0_149
.LBB0_110:
	movi.n	a9, 25
	j	.LBB0_149
.LBB0_111:
	movi.n	a9, 26
	j	.LBB0_149
.LBB0_112:
	movi.n	a9, 27
	j	.LBB0_149
.LBB0_113:
	movi.n	a9, 28
	j	.LBB0_149
.LBB0_114:
	movi.n	a9, 29
	j	.LBB0_149
.LBB0_115:
	movi.n	a9, 30
	j	.LBB0_149
.LBB0_116:
	movi.n	a9, 31
	j	.LBB0_149
.LBB0_117:
	movi.n	a9, 32
	j	.LBB0_149
.LBB0_118:
	movi.n	a9, 33
	j	.LBB0_149
.LBB0_119:
	movi.n	a9, 34
	j	.LBB0_149
.LBB0_120:
	movi.n	a9, 35
	j	.LBB0_149
.LBB0_121:
	movi.n	a9, 36
	j	.LBB0_149
.LBB0_122:
	movi.n	a9, 37
	j	.LBB0_149
.LBB0_123:
	movi.n	a9, 38
	j	.LBB0_149
.LBB0_124:
	movi.n	a9, 39
	j	.LBB0_149
.LBB0_125:
	movi.n	a9, 40
	j	.LBB0_149
.LBB0_126:
	movi.n	a9, 41
	j	.LBB0_149
.LBB0_127:
	movi.n	a9, 42
	j	.LBB0_149
.LBB0_128:
	movi.n	a9, 43
	j	.LBB0_149
.LBB0_129:
	movi.n	a9, 44
	j	.LBB0_149
.LBB0_130:
	movi.n	a9, 45
	j	.LBB0_149
.LBB0_131:
	movi.n	a9, 46
	j	.LBB0_149
.LBB0_132:
	movi.n	a9, 47
	j	.LBB0_149
.LBB0_133:
	movi.n	a9, 48
	j	.LBB0_149
.LBB0_134:
	movi.n	a9, 49
	j	.LBB0_149
.LBB0_135:
	movi.n	a9, 50
	j	.LBB0_149
.LBB0_136:
	movi.n	a9, 51
	j	.LBB0_149
.LBB0_137:
	movi.n	a9, 52
	j	.LBB0_149
.LBB0_138:
	movi.n	a9, 53
	j	.LBB0_149
.LBB0_139:
	movi.n	a9, 54
	j	.LBB0_149
.LBB0_140:
	movi.n	a9, 55
	j	.LBB0_149
.LBB0_141:
	movi.n	a9, 56
	j	.LBB0_149
.LBB0_142:
	movi.n	a9, 57
	j	.LBB0_149
.LBB0_143:
	movi.n	a9, 58
	j	.LBB0_149
.LBB0_144:
	movi.n	a9, 59
	j	.LBB0_149
.LBB0_145:
	movi.n	a9, 60
	j	.LBB0_149
.LBB0_146:
	movi.n	a9, 61
	j	.LBB0_149
.LBB0_147:
	movi.n	a9, 62
	j	.LBB0_149
.LBB0_148:
	movi.n	a9, 63
.LBB0_149:
	movi	a8, 255
	and	a10, a3, a8
	_slli	a11, a9, 4
	add.n	a11, a2, a11
	movi.n	a12, 1
	s8i	a12, a11, 14
	l32r	a13, .LCPI0_5
	s16i	a13, a11, 12
	s32i.n	a6, a11, 8
	s32i.n	a5, a11, 4
	s32i.n	a4, a11, 0
	addx2	a12, a10, a2
	movi	a10, 1050
	add.n	a11, a12, a10
	l16ui	a10, a11, 0
	beq	a10, a13, .LBB0_152
	bgeui	a10, 64, .LBB0_154
	_slli	a10, a10, 4
	add.n	a10, a2, a10
	s16i	a9, a10, 12
	j	.LBB0_153
.LBB0_152:
	movi	a10, 1028
	add.n	a10, a12, a10
	s16i	a9, a10, 0
.LBB0_153:
	s16i	a9, a11, 0
	addmi	a9, a2, 1024
	l32i.n	a10, a9, 0
	addi.n	a10, a10, 1
	s32i.n	a10, a9, 0
	mov.n	a2, a8
	retw.n
.LBB0_154:
	movi.n	a11, 64
	l32r	a12, .LCPI0_6
	l32r	a8, .LCPI0_7
	callx8	a8
.Lfunc_end0:
	.size	_RNvMs1_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation6timersINtB5_9TimerPoolKj40_E8scheduleCs3D6oIsrT79z_24wanted_text_xtensa_check, .Lfunc_end0-_RNvMs1_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation6timersINtB5_9TimerPoolKj40_E8scheduleCs3D6oIsrT79z_24wanted_text_xtensa_check

	.section	.text.wanted_award_bytes,"ax",@progbits
	.global	wanted_award_bytes
	.p2align	2
	.type	wanted_award_bytes,@function
wanted_award_bytes:
	entry	a1, 32
	movi	a2, 880
	retw.n
.Lfunc_end1:
	.size	wanted_award_bytes, .Lfunc_end1-wanted_award_bytes

	.section	.text.wanted_layer_alignment,"ax",@progbits
	.global	wanted_layer_alignment
	.p2align	2
	.type	wanted_layer_alignment,@function
wanted_layer_alignment:
	entry	a1, 32
	movi.n	a2, 8
	retw.n
.Lfunc_end2:
	.size	wanted_layer_alignment, .Lfunc_end2-wanted_layer_alignment

	.literal_position
	.literal .LCPI3_0, 283640
	.section	.text.wanted_layer_alignment,"ax",@progbits
	.section	.text.wanted_layer_bytes,"ax",@progbits
	.global	wanted_layer_bytes
	.p2align	2
	.type	wanted_layer_bytes,@function
wanted_layer_bytes:
	entry	a1, 32
	l32r	a2, .LCPI3_0
	retw.n
.Lfunc_end3:
	.size	wanted_layer_bytes, .Lfunc_end3-wanted_layer_bytes

	.literal_position
	.literal .LCPI4_0, 248656
	.literal .LCPI4_1, memset
	.literal .LCPI4_2, 239816
	.literal .LCPI4_3, 232080
	.literal .LCPI4_4, 224344
	.literal .LCPI4_5, 216608
	.literal .LCPI4_6, 208872
	.literal .LCPI4_7, 201136
	.literal .LCPI4_8, 193400
	.literal .LCPI4_9, 185664
	.literal .LCPI4_10, 177928
	.literal .LCPI4_11, 170192
	.literal .LCPI4_12, 162456
	.literal .LCPI4_13, 154720
	.literal .LCPI4_14, 146984
	.literal .LCPI4_15, 139248
	.literal .LCPI4_16, 131512
	.literal .LCPI4_17, 123776
	.literal .LCPI4_18, 116040
	.literal .LCPI4_19, 108304
	.literal .LCPI4_20, 100568
	.literal .LCPI4_21, 92832
	.literal .LCPI4_22, 85096
	.literal .LCPI4_23, 77360
	.literal .LCPI4_24, 69624
	.literal .LCPI4_25, 61892
	.literal .LCPI4_26, 61888
	.literal .LCPI4_27, 54156
	.literal .LCPI4_28, 54152
	.literal .LCPI4_29, 46420
	.literal .LCPI4_30, 46416
	.literal .LCPI4_31, 38684
	.literal .LCPI4_32, 38680
	.literal .LCPI4_33, 30948
	.literal .LCPI4_34, 30944
	.literal .LCPI4_35, 23212
	.literal .LCPI4_36, 23208
	.literal .LCPI4_37, 15476
	.literal .LCPI4_38, 15472
	.literal .LCPI4_39, 7740
	.literal .LCPI4_40, 7736
	.literal .LCPI4_41, 247584
	.literal .LCPI4_42, .Lanon.294733439e590bdc01191c1e643d7d20.7
	.literal .LCPI4_43, 248612
	.literal .LCPI4_44, memset
	.literal .LCPI4_45, 282536
	.literal .LCPI4_46, 281448
	.literal .LCPI4_47, 280360
	.literal .LCPI4_48, 279272
	.literal .LCPI4_49, 278184
	.literal .LCPI4_50, 277096
	.literal .LCPI4_51, 276008
	.literal .LCPI4_52, 274920
	.literal .LCPI4_53, 273832
	.literal .LCPI4_54, 272744
	.literal .LCPI4_55, 271656
	.literal .LCPI4_56, 270568
	.literal .LCPI4_57, 269480
	.literal .LCPI4_58, 268392
	.literal .LCPI4_59, 267304
	.literal .LCPI4_60, 266216
	.literal .LCPI4_61, 265128
	.literal .LCPI4_62, 264040
	.literal .LCPI4_63, 262952
	.literal .LCPI4_64, 261864
	.literal .LCPI4_65, 260776
	.literal .LCPI4_66, 259688
	.literal .LCPI4_67, 258600
	.literal .LCPI4_68, 257512
	.literal .LCPI4_69, 256424
	.literal .LCPI4_70, 255336
	.literal .LCPI4_71, 254248
	.literal .LCPI4_72, 253160
	.literal .LCPI4_73, 252072
	.literal .LCPI4_74, 250984
	.literal .LCPI4_75, 249896
	.literal .LCPI4_76, 248808
	.literal .LCPI4_77, 248784
	.literal .LCPI4_78, 248608
	.literal .LCPI4_79, 248792
	.literal .LCPI4_80, 247568
	.literal .LCPI4_81, 283636
	.literal .LCPI4_82, 283624
	.literal .LCPI4_83, 248804
	.section	.text.wanted_layer_bytes,"ax",@progbits
	.section	.text.wanted_layer_initialize,"ax",@progbits
	.global	wanted_layer_initialize
	.p2align	2
	.type	wanted_layer_initialize,@function
wanted_layer_initialize:
	entry	a1, 32
	l32r	a8, .LCPI4_0
	add.n	a10, a2, a8
	movi.n	a7, 0
	movi	a12, 128
	l32r	a8, .LCPI4_1
	mov.n	a11, a7
	callx8	a8
	l32r	a8, .LCPI4_2
	add.n	a8, a2, a8
	movi.n	a6, -1
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_3
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_4
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_5
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_6
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_7
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_8
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_9
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_10
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_11
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_12
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_13
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_14
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_15
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_16
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_17
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_18
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_19
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_20
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_21
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_22
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_23
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_24
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_25
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_26
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_27
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_28
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_29
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_30
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_31
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_32
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_33
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_34
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_35
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_36
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_37
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_38
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_39
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_40
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	s32i.n	a6, a2, 4
	s32i.n	a6, a2, 0
	l32r	a8, .LCPI4_41
	add.n	a8, a2, a8
	l32r	a12, .LCPI4_42
	l32i.n	a9, a12, 12
	l32i.n	a10, a12, 8
	l32i.n	a11, a12, 4
	l32i.n	a12, a12, 0
.LBB4_1:
	add.n	a13, a8, a7
	s32i.n	a9, a13, 12
	s32i.n	a10, a13, 8
	s32i.n	a11, a13, 4
	s32i.n	a12, a13, 0
	addi	a7, a7, 16
	movi	a13, 1024
	bne	a7, a13, .LBB4_1
	l32r	a8, .LCPI4_43
	add.n	a10, a2, a8
	movi	a11, 255
	movi.n	a12, 44
	l32r	a8, .LCPI4_44
	callx8	a8
	l32r	a8, .LCPI4_45
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_46
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_47
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_48
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_49
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_50
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_51
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_52
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_53
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_54
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_55
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_56
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_57
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_58
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_59
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_60
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_61
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_62
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_63
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_64
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_65
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_66
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_67
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_68
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_69
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_70
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_71
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_72
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_73
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_74
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_75
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_76
	add.n	a8, a2, a8
	s32i.n	a6, a8, 4
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_77
	add.n	a8, a2, a8
	movi.n	a9, 0
	s32i.n	a9, a8, 4
	s32i.n	a9, a8, 0
	l32r	a8, .LCPI4_78
	add.n	a8, a2, a8
	s32i.n	a9, a8, 0
	l32r	a8, .LCPI4_79
	add.n	a8, a2, a8
	s32i.n	a9, a8, 0
	l32r	a8, .LCPI4_80
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI4_81
	add.n	a8, a2, a8
	s8i	a9, a8, 0
	l32r	a8, .LCPI4_82
	add.n	a8, a2, a8
	s32i.n	a9, a8, 0
	l32r	a8, .LCPI4_83
	add.n	a8, a2, a8
	s8i	a9, a8, 0
	movi.n	a2, 1
	retw.n
.Lfunc_end4:
	.size	wanted_layer_initialize, .Lfunc_end4-wanted_layer_initialize

	.literal_position
	.literal .LCPI5_0, 283636
	.literal .LCPI5_1, 248804
	.literal .LCPI5_2, 247552
	.literal .LCPI5_3, 247568
	.literal .LCPI5_4, 248792
	.literal .LCPI5_5, 2147483647
	.literal .LCPI5_6, 1048575
	.literal .LCPI5_7, 2146435072
	.literal .LCPI5_8, -1048576
	.literal .LCPI5_9, 2145386496
	.literal .LCPI5_10, 247564
	.literal .LCPI5_11, 247560
	.literal .LCPI5_12, 247553
	.literal .LCPI5_13, .Lanon.294733439e590bdc01191c1e643d7d20.6
	.literal .LCPI5_14, .Lanon.294733439e590bdc01191c1e643d7d20.12
	.literal .LCPI5_15, memcpy
	.literal .LCPI5_16, 247576
	.literal .LCPI5_17, 247572
	.literal .LCPI5_18, 247566
	.literal .LCPI5_19, 248608
	.literal .LCPI5_20, 248634
	.literal .LCPI5_21, 247596
	.literal .LCPI5_22, 248612
	.literal .LCPI5_23, 247584
	.literal .LCPI5_24, 247577
	.literal .LCPI5_25, 247565
	.literal .LCPI5_26, 7736
	.literal .LCPI5_27, 7716
	.literal .LCPI5_28, 7712
	.literal .LCPI5_29, _RNvMNtCs9Mx6SmzW0h0_12wanted_round17text_presentationNtB2_5Actor11next_update
	.literal .LCPI5_30, memcpy
	.literal .LCPI5_31, memcpy
	.literal .LCPI5_32, memcpy
	.literal .LCPI5_33, memcpy
	.literal .LCPI5_34, memcpy
	.literal .LCPI5_35, memcpy
	.literal .LCPI5_36, 65535
	.literal .LCPI5_37, .Lanon.294733439e590bdc01191c1e643d7d20.10
	.literal .LCPI5_38, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI5_39, .Lanon.294733439e590bdc01191c1e643d7d20.9
	.literal .LCPI5_40, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI5_41, __subdf3
	.literal .LCPI5_42, __ledf2
	.literal .LCPI5_43, 7705
	.literal .LCPI5_44, 7703
	.literal .LCPI5_45, 7701
	.literal .LCPI5_46, 7702
	.literal .LCPI5_47, 7688
	.literal .LCPI5_48, .Lanon.294733439e590bdc01191c1e643d7d20.4
	.literal .LCPI5_49, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI5_50, 5256
	.literal .LCPI5_51, 7730
	.literal .LCPI5_52, memcpy
	.literal .LCPI5_53, _RNvMNtCs9Mx6SmzW0h0_12wanted_round17text_presentationNtB2_5Actor3new
	.literal .LCPI5_54, 7607
	.literal .LCPI5_55, memcpy
	.literal .LCPI5_56, 7729
	.literal .LCPI5_57, _RNvMNtCs9Mx6SmzW0h0_12wanted_round17text_presentationNtB2_5Actor11request_end
	.literal .LCPI5_58, _RNvMs1_NtCs9Mx6SmzW0h0_12wanted_round12win_sequenceNtB5_11TextVariant7binding
	.literal .LCPI5_59, 248784
	.literal .LCPI5_60, 7616
	.literal .LCPI5_61, memcpy
	.literal .LCPI5_62, _RNvMs1_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation6timersINtB5_9TimerPoolKj40_E8scheduleCs3D6oIsrT79z_24wanted_text_xtensa_check
	.literal .LCPI5_63, memcpy
	.literal .LCPI5_64, memcpy
	.literal .LCPI5_65, 248808
	.literal .LCPI5_66, 249876
	.literal .LCPI5_67, 249872
	.literal .LCPI5_68, memcpy
	.literal .LCPI5_69, _RNvMNtNtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resources6matrixNtB2_6Affine5valid
	.literal .LCPI5_70, 3176
	.literal .LCPI5_71, 3168
	.literal .LCPI5_72, 3160
	.literal .LCPI5_73, 3152
	.literal .LCPI5_74, 3180
	.literal .LCPI5_75, 3172
	.literal .LCPI5_76, 3164
	.literal .LCPI5_77, 3156
	.literal .LCPI5_78, 4800
	.literal .LCPI5_79, 4804
	.literal .LCPI5_80, 4808
	.literal .LCPI5_81, 4812
	.literal .LCPI5_82, 4816
	.literal .LCPI5_83, 4820
	.literal .LCPI5_84, 4824
	.literal .LCPI5_85, 4828
	.literal .LCPI5_86, memcpy
	.literal .LCPI5_87, memcpy
	.literal .LCPI5_88, 7700
	.literal .LCPI5_89, 5048
	.literal .LCPI5_90, 7692
	.literal .LCPI5_91, 7704
	.literal .LCPI5_92, memcpy
	.literal .LCPI5_93, memcpy
	.literal .LCPI5_94, .LJTI5_0
	.literal .LCPI5_95, 248816
	.literal .LCPI5_96, memcpy
	.literal .LCPI5_97, _RNvMs_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resourcesNtB4_9Resources11fit_content
	.literal .LCPI5_98, memcpy
	.literal .LCPI5_99, memcpy
	.literal .LCPI5_100, _RNvMs_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resourcesNtB4_9Resources6bounds
	.literal .LCPI5_101, memcpy
	.literal .LCPI5_102, 248817
	.literal .LCPI5_103, memcpy
	.literal .LCPI5_104, 248864
	.literal .LCPI5_105, _RNvMs_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resourcesNtB4_9Resources13number_bounds
	.literal .LCPI5_106, memcpy
	.literal .LCPI5_107, _RNvMNtCs9Mx6SmzW0h0_12wanted_round17text_presentationNtB2_5Actor19resolve_measurement
	.literal .LCPI5_108, 249840
	.literal .LCPI5_109, .Lanon.294733439e590bdc01191c1e643d7d20.1
	.literal .LCPI5_110, memcpy
	.literal .LCPI5_111, memcpy
	.literal .LCPI5_112, _RNvMs_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resourcesNtB4_9Resources6bounds
	.literal .LCPI5_113, memcpy
	.literal .LCPI5_114, memcpy
	.literal .LCPI5_115, _RNvMs_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resourcesNtB4_9Resources11fit_content
	.literal .LCPI5_116, memcpy
	.literal .LCPI5_117, _RNvMs_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resourcesNtB4_9Resources13number_matrix
	.literal .LCPI5_118, memcpy
	.literal .LCPI5_119, _RNvMs_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resourcesNtB4_9Resources13number_matrix
	.literal .LCPI5_120, 249192
	.literal .LCPI5_121, 249176
	.literal .LCPI5_122, 249160
	.literal .LCPI5_123, 249168
	.literal .LCPI5_124, 249184
	.literal .LCPI5_125, _RNvMNtNtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resources6matrixNtB2_6Affine4then
	.literal .LCPI5_126, 249272
	.literal .LCPI5_127, _RNvMs_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation7numbersNtB4_10NumberText12world_bounds
	.literal .LCPI5_128, 249248
	.literal .LCPI5_129, 249232
	.literal .LCPI5_130, 249216
	.literal .LCPI5_131, 249224
	.literal .LCPI5_132, 249240
	.literal .LCPI5_133, _RNvMNtNtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resources6matrixNtB2_6Affine4then
	.literal .LCPI5_134, 249408
	.literal .LCPI5_135, _RNvMs_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation7numbersNtB4_10NumberText12world_bounds
	.literal .LCPI5_136, _RNvMs_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resourcesNtB4_9Resources5outer
	.literal .LCPI5_137, _RNvMNtNtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resources6matrixNtB2_6Affine14signed_x_scale
	.literal .LCPI5_138, __subdf3
	.literal .LCPI5_139, -1075838976
	.literal .LCPI5_140, __muldf3
	.literal .LCPI5_141, __divdf3
	.literal .LCPI5_142, __muldf3
	.literal .LCPI5_143, __subdf3
	.literal .LCPI5_144, 1071644672
	.literal .LCPI5_145, __muldf3
	.literal .LCPI5_146, __divdf3
	.literal .LCPI5_147, __muldf3
	.literal .LCPI5_148, 248952
	.literal .LCPI5_149, 248953
	.literal .LCPI5_150, 1202590843
	.literal .LCPI5_151, -1080788255
	.literal .LCPI5_152, __adddf3
	.literal .LCPI5_153, 1072693248
	.literal .LCPI5_154, 248944
	.literal .LCPI5_155, memcpy
	.literal .LCPI5_156, .Lanon.294733439e590bdc01191c1e643d7d20.2
	.literal .LCPI5_157, _RNvNtNtCsl0oeNk2RCTH_4core5slice5index16slice_index_fail
	.literal .LCPI5_158, __adddf3
	.literal .LCPI5_159, __muldf3
	.literal .LCPI5_160, 249864
	.literal .LCPI5_161, _RNvNtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resources3set
	.literal .LCPI5_162, memset
	.literal .LCPI5_163, _RNvNtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resources3set
	.literal .LCPI5_164, 248880
	.literal .LCPI5_165, 248872
	.literal .LCPI5_166, 248888
	.literal .LCPI5_167, memcpy
	.literal .LCPI5_168, 248905
	.literal .LCPI5_169, 248906
	.literal .LCPI5_170, 248912
	.literal .LCPI5_171, memcpy
	.literal .LCPI5_172, 248945
	.literal .LCPI5_173, memcpy
	.literal .LCPI5_174, 249096
	.literal .LCPI5_175, memcpy
	.literal .LCPI5_176, 249152
	.literal .LCPI5_177, memcpy
	.literal .LCPI5_178, memcpy
	.literal .LCPI5_179, memcpy
	.literal .LCPI5_180, memset
	.literal .LCPI5_181, 249536
	.literal .LCPI5_182, 249528
	.literal .LCPI5_183, .Lanon.294733439e590bdc01191c1e643d7d20.5
	.literal .LCPI5_184, memcpy
	.literal .LCPI5_185, 249544
	.literal .LCPI5_186, _RNvMs_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation7numbersNtB4_10NumberText5apply
	.literal .LCPI5_187, _RNvMs_NtNtCs9Mx6SmzW0h0_12wanted_round17text_presentation9resourcesNtB4_9Resources13number_bounds
	.literal .LCPI5_188, memcpy
	.literal .LCPI5_189, _RNvMNtCs9Mx6SmzW0h0_12wanted_round17text_presentationNtB2_5Actor17set_number_bounds
	.literal .LCPI5_190, 34816
	.section	.text.wanted_layer_initialize,"ax",@progbits
	.section	.text.wanted_layer_registration,"ax",@progbits
	.global	wanted_layer_registration
	.p2align	2
	.type	wanted_layer_registration,@function
wanted_layer_registration:
	entry	a1, 16464
	l32r	a8, .LCPI5_0
	add.n	a6, a2, a8
	l8ui	a8, a6, 0
	movi.n	a7, 0
	beqz	a8, .LBB5_1
	j	.LBB5_68
.LBB5_1:
	l32r	a8, .LCPI5_1
	add.n	a3, a2, a8
	l8ui	a8, a3, 0
	beqz	a8, .LBB5_2
	j	.LBB5_68
.LBB5_2:
	l32r	a8, .LCPI5_3
	add.n	a9, a2, a8
	l32i.n	a8, a9, 0
	beqi	a8, -1, .LBB5_3
	j	.LBB5_68
.LBB5_3:
	l32r	a8, .LCPI5_4
	add.n	a8, a2, a8
	l32i.n	a8, a8, 0
	beqz	a8, .LBB5_4
	j	.LBB5_68
.LBB5_4:
	s32i	a9, a1, 180
	movi.n	a8, 1
	mov.n	a10, a8
	beq	a4, a7, .LBB5_6
	mov.n	a10, a7
.LBB5_6:
	l32r	a9, .LCPI5_5
	and	a9, a5, a9
	sub	a11, a9, a10
	l32r	a13, .LCPI5_6
	mov.n	a14, a8
	bltu	a11, a13, .LBB5_10
	mov.n	a14, a7
	mov.n	a10, a8
	beq	a4, a7, .LBB5_11
.LBB5_8:
	mov.n	a12, a10
	beq	a11, a13, .LBB5_12
.LBB5_9:
	mov.n	a12, a14
	mov.n	a11, a8
	bge	a5, a7, .LBB5_13
	j	.LBB5_14
.LBB5_10:
	mov.n	a10, a8
	bne	a4, a7, .LBB5_8
.LBB5_11:
	mov.n	a10, a7
	mov.n	a12, a10
	bne	a11, a13, .LBB5_9
.LBB5_12:
	mov.n	a11, a8
	blt	a5, a7, .LBB5_14
.LBB5_13:
	mov.n	a11, a7
.LBB5_14:
	l32r	a13, .LCPI5_7
	xor	a14, a9, a13
	or	a15, a4, a14
	mov.n	a14, a8
	bne	a15, a7, .LBB5_15
	j	.LBB5_64
.LBB5_15:
	mov.n	a14, a7
	and	a15, a12, a11
	mov.n	a12, a8
	blt	a13, a9, .LBB5_16
	j	.LBB5_65
.LBB5_16:
	or	a14, a15, a14
	beq	a9, a13, .LBB5_18
.LBB5_17:
	mov.n	a10, a12
.LBB5_18:
	or	a10, a14, a10
	l32r	a12, .LCPI5_8
	add.n	a9, a9, a12
	l32r	a12, .LCPI5_9
	bltu	a9, a12, .LBB5_20
	mov.n	a8, a7
.LBB5_20:
	and	a8, a8, a11
	or	a8, a10, a8
	beqz	a8, .LBB5_21
	j	.LBB5_68
.LBB5_21:
	s32i	a6, a1, 68
	l32r	a8, .LCPI5_2
	add.n	a7, a2, a8
	s8i	a4, a7, 0
	l32r	a8, .LCPI5_10
	add.n	a8, a2, a8
	movi.n	a6, 0
	s32i	a8, a1, 128
	s16i	a6, a8, 0
	l32r	a8, .LCPI5_11
	add.n	a8, a2, a8
	s32i	a8, a1, 120
	s32i.n	a6, a8, 0
	l32r	a8, .LCPI5_12
	add.n	a8, a2, a8
	extui	a9, a5, 16, 16
	s8i	a9, a8, 5
	srli	a9, a5, 8
	s8i	a9, a8, 4
	extui	a9, a5, 24, 8
	s8i	a9, a8, 6
	movi.n	a9, 24
	ssl	a9
	src	a9, a5, a4
	s8i	a9, a8, 0
	extui	a10, a9, 24, 8
	s8i	a10, a8, 3
	extui	a10, a9, 16, 16
	s8i	a10, a8, 2
	srli	a9, a9, 8
	s8i	a9, a8, 1
	s32i	a6, a1, 196
	movi.n	a5, 1
	s32i	a5, a1, 192
	l32r	a8, .LCPI5_13
	s32i.n	a8, a1, 56
	s32i	a8, a1, 188
	movi.n	a8, 2
	s32i.n	a8, a1, 60
	s8i	a8, a1, 204
	movi	a8, 208
	add.n	a8, a1, a8
	addi	a10, a8, 0
	l32r	a11, .LCPI5_14
	movi	a12, 96
	l32r	a8, .LCPI5_15
	callx8	a8
	mov.n	a12, a6
	l32r	a8, .LCPI5_16
	add.n	a8, a2, a8
	s32i	a8, a1, 116
	l8ui	a8, a8, 0
	s32i	a8, a1, 144
	l32r	a8, .LCPI5_17
	add.n	a8, a2, a8
	s32i	a8, a1, 112
	l32i.n	a8, a8, 0
	s32i	a8, a1, 140
	l32r	a8, .LCPI5_18
	add.n	a8, a2, a8
	s32i	a8, a1, 108
	l16ui	a8, a8, 0
	s32i	a8, a1, 104
	l32i.n	a8, a7, 0
	s32i	a8, a1, 176
	movi.n	a8, -1
	s32i	a8, a1, 92
	l32i	a9, a1, 180
	s32i.n	a8, a9, 0
	movi	a8, 240
	movi	a9, 152
	addmi	a9, a9, 8192
	add.n	a9, a1, a9
	addi	a9, a9, 0
	add.n	a8, a9, a8
	s32i	a8, a1, 88
	l32r	a8, .LCPI5_19
	add.n	a8, a2, a8
	s32i	a8, a1, 96
	l32r	a8, .LCPI5_20
	add.n	a8, a2, a8
	s32i	a8, a1, 136
	l32r	a8, .LCPI5_21
	add.n	a14, a2, a8
	l32r	a8, .LCPI5_22
	add.n	a15, a2, a8
	l32r	a8, .LCPI5_23
	add.n	a8, a2, a8
	s32i	a8, a1, 160
	l32r	a8, .LCPI5_24
	add.n	a6, a2, a8
	l32r	a8, .LCPI5_25
	add.n	a8, a2, a8
	s32i	a8, a1, 100
	addi	a8, a9, 89
	s32i	a8, a1, 84
	addi	a8, a9, 56
	s32i	a8, a1, 80
	addi	a8, a9, 50
	s32i	a8, a1, 76
	addi	a8, a9, 32
	s32i	a8, a1, 72
	s32i	a7, a1, 124
	l32i.n	a8, a7, 4
	s32i	a8, a1, 172
	mov.n	a8, a12
	s32i	a5, a1, 152
	s32i	a3, a1, 64
	s32i	a6, a1, 132
	s32i	a14, a1, 168
	s32i	a15, a1, 164
.LBB5_22:
	l8ui	a9, a6, 6
	movi	a10, 206
	addmi	a10, a10, 16128
	add.n	a10, a1, a10
	s8i	a9, a10, 0
	l8ui	a9, a6, 4
	l8ui	a10, a6, 5
	_slli	a10, a10, 8
	or	a9, a10, a9
	movi	a10, 204
	addmi	a10, a10, 16128
	add.n	a10, a1, a10
	s16i	a9, a10, 0
	l8ui	a9, a6, 0
	l8ui	a10, a6, 1
	_slli	a10, a10, 8
	or	a9, a10, a9
	l8ui	a10, a6, 2
	_slli	a10, a10, 16
	l8ui	a11, a6, 3
	_slli	a11, a11, 24
	or	a10, a11, a10
	or	a9, a10, a9
	movi	a10, 200
	addmi	a10, a10, 16128
	add.n	a10, a1, a10
	s32i.n	a9, a10, 0
	and	a8, a8, a5
	movi	a9, 254
	s32i	a9, a1, 148
	movi	a9, 255
	s32i	a9, a1, 156
	beqz	a8, .LBB5_30
	movi	a4, 255
	l32i	a8, a1, 144
	and	a9, a8, a4
	movi.n	a8, 31
	bgeu	a8, a9, .LBB5_24
	j	.LBB5_30
.LBB5_24:
	l32r	a8, .LCPI5_26
	mull	a8, a9, a8
	add.n	a8, a2, a8
	l32i.n	a10, a8, 4
	l32i.n	a11, a8, 0
	and	a10, a11, a10
	bnei	a10, -1, .LBB5_25
	j	.LBB5_30
.LBB5_25:
	l32r	a10, .LCPI5_27
	add.n	a10, a8, a10
	l8ui	a10, a10, 0
	beq	a10, a9, .LBB5_26
	j	.LBB5_30
.LBB5_26:
	l32r	a9, .LCPI5_28
	add.n	a9, a8, a9
	l32i.n	a9, a9, 0
	l32i	a10, a1, 140
	beq	a9, a10, .LBB5_27
	j	.LBB5_30
.LBB5_27:
	l32i	a9, a8, 100
	l32i	a10, a8, 96
	and	a9, a10, a9
	bnei	a9, -1, .LBB5_28
	j	.LBB5_30
.LBB5_28:
	s32i	a12, a1, 184
	addi	a11, a8, 96
	movi	a8, 152
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	addi	a10, a8, 0
	l32r	a8, .LCPI5_29
	callx8	a8
	l32i	a10, a1, 72
	l8ui	a8, a10, 16
	movi	a9, 120
	addmi	a9, a9, 16128
	add.n	a9, a1, a9
	s8i	a8, a9, 0
	l16ui	a8, a10, 12
	l16ui	a9, a10, 14
	_slli	a9, a9, 16
	or	a8, a9, a8
	movi	a9, 116
	addmi	a9, a9, 16128
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l16ui	a8, a10, 8
	l16ui	a9, a10, 10
	_slli	a9, a9, 16
	or	a8, a9, a8
	movi	a9, 112
	addmi	a9, a9, 16128
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l16ui	a8, a10, 4
	l16ui	a9, a10, 6
	_slli	a9, a9, 16
	or	a8, a9, a8
	movi	a9, 108
	addmi	a9, a9, 16128
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l16ui	a8, a10, 0
	l16ui	a9, a10, 2
	_slli	a9, a9, 16
	or	a8, a9, a8
	movi	a9, 104
	addmi	a9, a9, 16128
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32i	a9, a1, 76
	l16ui	a8, a9, 4
	movi.n	a10, 92
	addmi	a10, a10, 15872
	add.n	a10, a1, a10
	s16i	a8, a10, 0
	l16ui	a8, a9, 0
	l16ui	a9, a9, 2
	_slli	a9, a9, 16
	or	a8, a9, a8
	movi.n	a9, 88
	addmi	a9, a9, 15872
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32i	a10, a1, 80
	l16ui	a8, a10, 4
	l16ui	a9, a10, 6
	_slli	a9, a9, 16
	or	a8, a9, a8
	s32i	a8, a1, 468
	l16ui	a8, a10, 8
	l16ui	a9, a10, 10
	_slli	a9, a9, 16
	or	a8, a9, a8
	s32i	a8, a1, 472
	l16ui	a8, a10, 12
	l16ui	a9, a10, 14
	_slli	a9, a9, 16
	or	a8, a9, a8
	s32i	a8, a1, 476
	l16ui	a8, a10, 16
	l16ui	a9, a10, 18
	_slli	a9, a9, 16
	or	a8, a9, a8
	s32i	a8, a1, 480
	l16ui	a8, a10, 20
	l16ui	a9, a10, 22
	_slli	a9, a9, 16
	or	a8, a9, a8
	s32i	a8, a1, 484
	l16ui	a8, a10, 24
	l16ui	a9, a10, 26
	_slli	a9, a9, 16
	or	a8, a9, a8
	s32i	a8, a1, 488
	l16ui	a8, a10, 28
	l16ui	a9, a10, 30
	_slli	a9, a9, 16
	or	a8, a9, a8
	s32i	a8, a1, 492
	l16ui	a8, a10, 0
	l16ui	a9, a10, 2
	_slli	a9, a9, 16
	or	a8, a9, a8
	s32i	a8, a1, 464
	movi	a8, 180
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i.n	a8, a1, 16
	movi	a8, 176
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i.n	a8, a1, 20
	movi	a8, 172
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i.n	a8, a1, 24
	movi	a8, 168
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i.n	a8, a1, 28
	movi	a8, 164
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s32i.n	a8, a1, 52
	movi	a8, 160
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i.n	a8, a1, 48
	movi	a8, 152
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	l8ui	a5, a8, 0
	movi	a8, 201
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s32i.n	a8, a1, 32
	movi	a8, 167
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s32i.n	a8, a1, 44
	movi	a8, 165
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s32i.n	a8, a1, 40
	movi	a8, 166
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s32i.n	a8, a1, 36
	movi	a8, 240
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s32i.n	a8, a1, 12
	movi	a8, 728
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi	a12, 151
	l32r	a8, .LCPI5_30
	l32i	a11, a1, 84
	callx8	a8
	movi	a8, 208
	addmi	a8, a8, 15872
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi.n	a12, 56
	l32r	a8, .LCPI5_31
	l32i	a11, a1, 88
	callx8	a8
	movi	a8, 254
	bne	a5, a8, .LBB5_29
	j	.LBB5_93
.LBB5_29:
	movi	a8, 196
	addmi	a8, a8, 8448
	add.n	a8, a1, a8
	l32i.n	a6, a8, 0
	movi	a8, 192
	addmi	a8, a8, 8448
	add.n	a8, a1, a8
	l32i.n	a7, a8, 0
	movi	a8, 120
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	movi	a9, 536
	add.n	a9, a1, a9
	s8i	a8, a9, 0
	movi	a8, 116
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 532
	movi	a8, 112
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 528
	movi	a8, 108
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 524
	movi	a8, 104
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 520
	movi.n	a8, 88
	addmi	a8, a8, 15872
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 560
	movi.n	a8, 92
	addmi	a8, a8, 15872
	add.n	a8, a1, a8
	l16ui	a8, a8, 0
	movi	a9, 564
	add.n	a9, a1, a9
	s16i	a8, a9, 0
	l32i	a8, a1, 464
	movi	a9, 248
	addmi	a9, a9, 16128
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32i	a8, a1, 468
	movi	a9, 252
	addmi	a9, a9, 16128
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32i	a8, a1, 472
	movi.n	a9, 0
	addmi	a9, a9, 16384
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32i	a8, a1, 476
	movi.n	a9, 4
	addmi	a9, a9, 16384
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32i	a8, a1, 480
	movi.n	a9, 8
	addmi	a9, a9, 16384
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32i	a8, a1, 484
	movi.n	a9, 12
	addmi	a9, a9, 16384
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32i	a8, a1, 488
	movi.n	a9, 16
	addmi	a9, a9, 16384
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32i	a8, a1, 492
	movi.n	a9, 20
	addmi	a9, a9, 16384
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	movi	a8, 577
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi	a8, 728
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi	a12, 151
	l32r	a8, .LCPI5_32
	callx8	a8
	movi	a8, 112
	addmi	a8, a8, 15872
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi	a8, 208
	addmi	a8, a8, 15872
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi.n	a12, 56
	l32r	a8, .LCPI5_33
	callx8	a8
	l32i	a12, a1, 184
	l32i	a14, a1, 168
	l32i	a15, a1, 164
	beq	a5, a4, .LBB5_30
	j	.LBB5_95
.LBB5_30:
	movi.n	a3, 63
.LBB5_31:
	l16ui	a6, a15, 0
	beqz	a12, .LBB5_36
	mov.n	a8, a12
.LBB5_33:
	mov.n	a7, a6
	l32r	a9, .LCPI5_36
	and	a10, a7, a9
	bne	a10, a9, .LBB5_34
	j	.LBB5_66
.LBB5_34:
	l32r	a9, .LCPI5_36
	and	a10, a7, a9
	bgeu	a3, a10, .LBB5_35
	j	.LBB5_161
.LBB5_35:
	_slli	a9, a10, 4
	add.n	a9, a14, a9
	l16ui	a6, a9, 0
	addi.n	a8, a8, -1
	bnez	a8, .LBB5_33
	j	.LBB5_37
.LBB5_36:
	l32r	a7, .LCPI5_36
.LBB5_37:
	l32r	a8, .LCPI5_36
	and	a9, a6, a8
	bne	a9, a8, .LBB5_38
	j	.LBB5_66
.LBB5_38:
	s32i	a12, a1, 184
	l32r	a8, .LCPI5_36
	and	a10, a6, a8
	bgeu	a3, a10, .LBB5_39
	j	.LBB5_182
.LBB5_39:
	_slli	a8, a10, 4
	l32i	a9, a1, 160
	add.n	a5, a9, a8
	l32i.n	a10, a5, 0
	l32i.n	a11, a5, 4
	l32r	a8, .LCPI5_41
	l32i	a12, a1, 176
	l32i	a13, a1, 172
	callx8	a8
	s32i.n	a10, a5, 0
	s32i.n	a11, a5, 4
	movi.n	a4, 0
	l32r	a8, .LCPI5_42
	mov.n	a12, a4
	mov.n	a13, a4
	callx8	a8
	mov.n	a11, a4
	l32i	a12, a1, 184
	addi.n	a12, a12, 1
	l32i	a14, a1, 168
	l32i	a15, a1, 164
	bge	a11, a10, .LBB5_40
	j	.LBB5_31
.LBB5_40:
	s8i	a11, a5, 14
	l32r	a9, .LCPI5_36
	and	a10, a7, a9
	l16ui	a8, a5, 12
	beq	a10, a9, .LBB5_42
	l32r	a9, .LCPI5_36
	and	a9, a7, a9
	_slli	a9, a9, 4
	add.n	a9, a14, a9
	s16i	a8, a9, 0
	j	.LBB5_43
.LBB5_42:
	s16i	a8, a15, 0
.LBB5_43:
	l32i	a10, a1, 156
	l32i.n	a4, a5, 8
	l32r	a8, .LCPI5_36
	and	a8, a6, a8
	l32i	a9, a1, 136
	l16ui	a9, a9, 0
	bne	a9, a8, .LBB5_45
	l32i	a8, a1, 136
	s16i	a7, a8, 0
.LBB5_45:
	l32i	a9, a1, 96
	l32i.n	a8, a9, 0
	addi.n	a8, a8, -1
	s32i.n	a8, a9, 0
	srli	a13, a4, 1
	and	a9, a13, a10
	movi.n	a8, 31
	l32i	a6, a1, 132
	bgeu	a8, a9, .LBB5_46
	j	.LBB5_55
.LBB5_46:
	s32i	a9, a1, 184
	mov.n	a7, a11
	and	a8, a13, a8
	l32r	a9, .LCPI5_26
	mull	a8, a8, a9
	add.n	a11, a2, a8
	l32i.n	a8, a11, 4
	l32i.n	a9, a11, 0
	and	a8, a9, a8
	l32i	a5, a1, 152
	l32i	a10, a1, 144
	beqi	a8, -1, .LBB5_56
	l32r	a8, .LCPI5_27
	add.n	a8, a11, a8
	l8ui	a8, a8, 0
	l32i	a9, a1, 184
	bne	a8, a9, .LBB5_56
	srli	a9, a4, 9
	l32r	a8, .LCPI5_28
	add.n	a8, a11, a8
	l32i.n	a8, a8, 0
	bne	a8, a9, .LBB5_56
	s32i.n	a13, a1, 52
	mov.n	a6, a12
	s32i.n	a9, a1, 48
	movi.n	a9, 1
	mov.n	a3, a4
	and	a8, a4, a9
	bnez	a8, .LBB5_50
	j	.LBB5_141
.LBB5_50:
	l32i	a8, a11, 100
	l32i	a10, a11, 96
	and	a12, a10, a8
	bnei	a12, -1, .LBB5_51
	j	.LBB5_97
.LBB5_51:
	or	a8, a10, a8
	bnez	a8, .LBB5_52
	j	.LBB5_97
.LBB5_52:
	l32r	a8, .LCPI5_43
	add.n	a8, a11, a8
	l8ui	a8, a8, 0
	and	a8, a8, a9
	beqz	a8, .LBB5_53
	j	.LBB5_97
.LBB5_53:
	l32r	a8, .LCPI5_44
	mov.n	a12, a11
	add.n	a8, a11, a8
	l8ui	a8, a8, 0
	beqz	a8, .LBB5_58
.LBB5_54:
	mov.n	a8, a9
	j	.LBB5_63
.LBB5_55:
	mov.n	a8, a11
	l32i	a5, a1, 152
	l32i	a10, a1, 144
	j	.LBB5_57
.LBB5_56:
	mov.n	a11, a7
	mov.n	a8, a11
.LBB5_57:
	l32i	a9, a1, 124
	l32i	a13, a1, 176
	s32i.n	a13, a9, 0
	l32i	a13, a1, 172
	s32i.n	a13, a9, 4
	l32i	a9, a1, 120
	s32i.n	a12, a9, 0
	l32i	a9, a1, 128
	s8i	a11, a9, 0
	l32i	a9, a1, 100
	s8i	a11, a9, 0
	l32i	a9, a1, 108
	l32i	a13, a1, 104
	s16i	a13, a9, 0
	l32i	a9, a1, 140
	l32i	a13, a1, 112
	s32i.n	a9, a13, 0
	s32i	a10, a1, 144
	l32i	a9, a1, 116
	s8i	a10, a9, 0
	movi	a9, 206
	addmi	a9, a9, 16128
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	s8i	a9, a6, 6
	movi	a9, 205
	addmi	a9, a9, 16128
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	s8i	a9, a6, 5
	movi	a9, 204
	addmi	a9, a9, 16128
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	s8i	a9, a6, 4
	movi	a9, 203
	addmi	a9, a9, 16128
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	s8i	a9, a6, 3
	movi	a9, 202
	addmi	a9, a9, 16128
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	s8i	a9, a6, 2
	movi	a9, 201
	addmi	a9, a9, 16128
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	s8i	a9, a6, 1
	movi	a9, 200
	addmi	a9, a9, 16128
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	s8i	a9, a6, 0
	l32i	a9, a1, 92
	l32i	a10, a1, 180
	s32i.n	a9, a10, 0
	j	.LBB5_22
.LBB5_58:
	l32r	a8, .LCPI5_46
	add.n	a8, a12, a8
	l8ui	a8, a8, 0
	bnez	a8, .LBB5_54
	l32r	a8, .LCPI5_45
	add.n	a8, a12, a8
	l8ui	a10, a8, 0
	movi.n	a8, 1
	and	a10, a10, a8
	bnez	a10, .LBB5_54
	l32r	a9, .LCPI5_45
	mov.n	a10, a12
	add.n	a9, a10, a9
	s8i	a8, a9, 0
	l32r	a9, .LCPI5_47
	add.n	a9, a10, a9
	l32i.n	a10, a9, 0
	bnei	a10, 8, .LBB5_61
	j	.LBB5_97
.LBB5_61:
	movi.n	a9, 7
	bgeu	a9, a10, .LBB5_62
	j	.LBB5_184
.LBB5_62:
	movi	a9, 304
	mull	a9, a10, a9
	add.n	a9, a12, a9
	l32r	a10, .LCPI5_50
	add.n	a9, a9, a10
	movi.n	a10, 9
	s8i	a10, a9, 0
	l32r	a9, .LCPI5_47
	add.n	a9, a12, a9
	l32i.n	a10, a9, 0
	addi.n	a10, a10, 1
	s32i.n	a10, a9, 0
.LBB5_63:
	l32i.n	a9, a1, 48
	s32i	a9, a1, 140
	l32i.n	a10, a1, 52
	l32i	a5, a1, 152
	mov.n	a12, a6
	l32i	a6, a1, 132
	l32i	a14, a1, 168
	l32i	a15, a1, 164
	mov.n	a11, a7
	j	.LBB5_57
.LBB5_64:
	and	a15, a12, a11
	mov.n	a12, a8
	bge	a13, a9, .LBB5_65
	j	.LBB5_16
.LBB5_65:
	mov.n	a12, a7
	or	a14, a15, a14
	beq	a9, a13, .LBB5_185
	j	.LBB5_17
.LBB5_185:
	j	.LBB5_18
.LBB5_66:
	l32i	a6, a1, 148
	mov.n	a4, a6
.LBB5_67:
	movi	a8, 240
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	movi	a9, 576
	add.n	a9, a1, a9
	s8i	a8, a9, 0
	movi	a8, 236
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 572
	movi	a8, 232
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 568
	movi	a8, 228
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 564
	movi	a8, 224
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 560
	l32i	a8, a1, 456
	s32i	a8, a1, 552
	l16ui	a8, a1, 460
	movi	a9, 556
	add.n	a9, a1, a9
	s16i	a8, a9, 0
	movi	a8, 152
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 520
	movi	a8, 156
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 524
	movi	a8, 160
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 528
	movi	a8, 164
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 532
	movi	a8, 168
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 536
	movi	a8, 172
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 540
	movi	a8, 176
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 544
	movi	a8, 180
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 548
	movi	a8, 577
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi	a8, 304
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi	a12, 151
	l32r	a8, .LCPI5_63
	callx8	a8
	movi	a8, 464
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi.n	a8, 48
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi.n	a12, 56
	l32r	a8, .LCPI5_64
	callx8	a8
	l32i	a7, a1, 152
	l32i	a11, a1, 156
	bne	a4, a6, .LBB5_69
.LBB5_68:
	movi.n	a8, 1
	and	a2, a7, a8
	retw.n
.LBB5_69:
	bne	a4, a11, .LBB5_70
	j	.LBB5_178
.LBB5_70:
	l32i.n	a8, a1, 52
	and	a8, a8, a11
	_slli	a9, a5, 8
	or	a6, a9, a8
	movi.n	a7, 0
	l32r	a9, .LCPI5_65
	movi	a10, 1088
	l32i	a8, a1, 144
	and	a8, a8, a11
	mov.n	a11, a7
	j	.LBB5_72
.LBB5_71:
	add.n	a11, a11, a10
	l32r	a12, .LCPI5_190
	beq	a11, a12, .LBB5_68
.LBB5_72:
	add.n	a5, a2, a11
	add.n	a12, a5, a9
	l32i.n	a13, a12, 4
	l32i.n	a12, a12, 0
	and	a12, a12, a13
	beqi	a12, -1, .LBB5_71
	l32r	a12, .LCPI5_66
	add.n	a12, a5, a12
	l8ui	a12, a12, 0
	bne	a12, a8, .LBB5_71
	l32r	a12, .LCPI5_67
	add.n	a12, a5, a12
	l32i.n	a12, a12, 0
	bne	a12, a3, .LBB5_71
	movi.n	a9, 31
	bltu	a9, a8, .LBB5_68
	l32r	a9, .LCPI5_26
	mull	a9, a8, a9
	add.n	a2, a2, a9
	l32i.n	a9, a2, 4
	l32i.n	a10, a2, 0
	and	a9, a10, a9
	beqi	a9, -1, .LBB5_68
	l32r	a9, .LCPI5_27
	add.n	a9, a2, a9
	l8ui	a9, a9, 0
	bne	a9, a8, .LBB5_68
	l32r	a8, .LCPI5_28
	add.n	a8, a2, a8
	l32i.n	a8, a8, 0
	beq	a8, a3, .LBB5_79
	j	.LBB5_68
.LBB5_79:
	s32i	a4, a1, 184
	l32i	a8, a2, 100
	l32i	a9, a2, 96
	and	a8, a9, a8
	bnei	a8, -1, .LBB5_80
	j	.LBB5_68
.LBB5_80:
	s32i	a7, a1, 152
	l32r	a8, .LCPI5_65
	s32i	a8, a1, 180
	movi	a8, 152
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	addi	a7, a8, 0
	movi	a8, 208
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi	a12, 96
	l32r	a8, .LCPI5_68
	mov.n	a10, a7
	callx8	a8
	l32r	a8, .LCPI5_69
	mov.n	a10, a7
	callx8	a8
	bnez	a10, .LBB5_81
	j	.LBB5_176
.LBB5_81:
	l32r	a8, .LCPI5_70
	add.n	a8, a2, a8
	l32i.n	a8, a8, 0
	movi	a9, 176
	addmi	a9, a9, 8192
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32r	a8, .LCPI5_71
	add.n	a8, a2, a8
	l32i.n	a8, a8, 0
	movi	a9, 168
	addmi	a9, a9, 8192
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32r	a8, .LCPI5_72
	add.n	a8, a2, a8
	l32i.n	a8, a8, 0
	movi	a9, 160
	addmi	a9, a9, 8192
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32r	a8, .LCPI5_73
	add.n	a8, a2, a8
	l32i.n	a8, a8, 0
	movi	a9, 152
	addmi	a9, a9, 8192
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32r	a8, .LCPI5_74
	add.n	a8, a2, a8
	l32i.n	a8, a8, 0
	movi	a9, 180
	addmi	a9, a9, 8192
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32r	a8, .LCPI5_75
	add.n	a8, a2, a8
	l32i.n	a8, a8, 0
	movi	a9, 172
	addmi	a9, a9, 8192
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32r	a8, .LCPI5_76
	add.n	a8, a2, a8
	l32i.n	a8, a8, 0
	movi	a9, 164
	addmi	a9, a9, 8192
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32r	a8, .LCPI5_77
	add.n	a8, a2, a8
	l32i.n	a8, a8, 0
	movi	a9, 156
	addmi	a9, a9, 8192
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32r	a8, .LCPI5_78
	add.n	a8, a2, a8
	l32i.n	a8, a8, 0
	movi	a9, 184
	addmi	a9, a9, 8192
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32r	a8, .LCPI5_79
	add.n	a8, a2, a8
	l32i.n	a8, a8, 0
	movi	a9, 188
	addmi	a9, a9, 8192
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32r	a8, .LCPI5_80
	add.n	a8, a2, a8
	l32i.n	a8, a8, 0
	movi	a9, 192
	addmi	a9, a9, 8192
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32r	a8, .LCPI5_81
	add.n	a8, a2, a8
	l32i.n	a8, a8, 0
	movi	a9, 196
	addmi	a9, a9, 8192
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32r	a8, .LCPI5_82
	add.n	a8, a2, a8
	l32i.n	a8, a8, 0
	movi	a9, 200
	addmi	a9, a9, 8192
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32r	a8, .LCPI5_83
	add.n	a8, a2, a8
	l32i.n	a8, a8, 0
	movi	a9, 204
	addmi	a9, a9, 8192
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32r	a8, .LCPI5_84
	add.n	a8, a2, a8
	l32i.n	a8, a8, 0
	movi	a9, 208
	addmi	a9, a9, 8192
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32r	a8, .LCPI5_85
	add.n	a8, a2, a8
	l32i.n	a8, a8, 0
	movi	a9, 212
	addmi	a9, a9, 8192
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	movi	a8, 448
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 176
	movi	a8, 504
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 172
	movi	a8, 1352
	add.n	a8, a2, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 164
	movi	a8, 1356
	add.n	a8, a2, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 160
	movi	a8, 128
	movi	a9, 728
	add.n	a9, a1, a9
	addi	a3, a9, 0
	add.n	a10, a3, a8
	l32i	a8, a2, 400
	s32i	a8, a1, 148
	l32i	a8, a2, 404
	s32i	a8, a1, 144
	l32i	a8, a2, 416
	s32i	a8, a1, 140
	l32i	a8, a2, 420
	s32i	a8, a1, 136
	l32i	a8, a2, 408
	s32i	a8, a1, 132
	l32i	a8, a2, 412
	s32i	a8, a1, 128
	l32i	a8, a2, 456
	s32i	a8, a1, 124
	l32i	a8, a2, 460
	s32i	a8, a1, 120
	l32i	a8, a2, 472
	s32i	a8, a1, 116
	l32i	a8, a2, 476
	s32i	a8, a1, 108
	l32i	a8, a2, 464
	s32i	a8, a1, 104
	l32i	a8, a2, 468
	s32i	a8, a1, 96
	addmi	a11, a2, 512
	movi.n	a12, 48
	l32r	a8, .LCPI5_86
	callx8	a8
	movi	a8, 560
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 112
	movi	a8, 567
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	movi	a9, 310
	add.n	a9, a1, a9
	s8i	a8, a9, 0
	movi	a8, 565
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	movi	a9, 566
	add.n	a9, a2, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 8
	or	a8, a9, a8
	s16i	a8, a1, 308
	movi	a8, 561
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	movi	a9, 562
	add.n	a9, a2, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 8
	or	a8, a9, a8
	movi	a9, 563
	add.n	a9, a2, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 16
	movi	a10, 564
	add.n	a10, a2, a10
	l8ui	a10, a10, 0
	_slli	a10, a10, 24
	or	a9, a10, a9
	or	a8, a9, a8
	s32i	a8, a1, 304
	movi	a8, 1526
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 100
	movi	a8, 656
	add.n	a11, a2, a8
	l32i	a8, a2, 800
	s32i	a8, a1, 64
	l32i	a4, a2, 804
	movi	a8, 304
	add.n	a8, a1, a8
	addi	a8, a8, 0
	s32i	a8, a1, 88
	addi.n	a10, a8, 7
	movi.n	a12, 56
	l32r	a8, .LCPI5_87
	callx8	a8
	l32r	a8, .LCPI5_88
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 84
	l32r	a8, .LCPI5_45
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 80
	l32r	a8, .LCPI5_89
	add.n	a8, a2, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 76
	l32r	a8, .LCPI5_44
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 72
	l32r	a8, .LCPI5_90
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	s32i.n	a8, a1, 52
	l32r	a8, .LCPI5_91
	add.n	a8, a2, a8
	l8ui	a7, a8, 0
	movi	a8, 152
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi.n	a12, 64
	l32r	a8, .LCPI5_92
	s32i	a3, a1, 168
	mov.n	a10, a3
	callx8	a8
	s32i	a4, a1, 852
	l32i	a8, a1, 64
	s32i	a8, a1, 848
	l32i	a8, a1, 96
	s32i	a8, a1, 844
	l32i	a8, a1, 104
	s32i	a8, a1, 840
	l32i	a8, a1, 108
	s32i	a8, a1, 836
	l32i	a8, a1, 116
	s32i	a8, a1, 832
	l32i	a8, a1, 120
	s32i	a8, a1, 828
	l32i	a8, a1, 124
	s32i	a8, a1, 824
	l32i	a8, a1, 128
	s32i	a8, a1, 812
	l32i	a8, a1, 132
	s32i	a8, a1, 808
	l32i	a8, a1, 136
	s32i	a8, a1, 804
	l32i	a8, a1, 140
	s32i	a8, a1, 800
	l32i	a8, a1, 144
	s32i	a8, a1, 796
	l32i	a8, a1, 148
	s32i	a8, a1, 792
	l32i	a8, a1, 160
	s32i	a8, a1, 820
	l32i	a8, a1, 164
	s32i	a8, a1, 816
	movi.n	a4, 1
	and	a9, a7, a4
	movi.n	a3, 0
	l32i	a8, a1, 112
	mov.n	a10, a8
	bne	a9, a3, .LBB5_83
	mov.n	a8, a4
.LBB5_83:
	l32i.n	a9, a1, 52
	bne	a9, a3, .LBB5_85
	mov.n	a8, a10
.LBB5_85:
	movi	a9, 904
	add.n	a9, a1, a9
	s8i	a8, a9, 0
	movi	a8, 177
	l32i	a9, a1, 168
	add.n	a10, a9, a8
	movi.n	a12, 63
	l32r	a8, .LCPI5_93
	l32i	a11, a1, 88
	callx8	a8
	l32i	a8, a1, 72
	movi	a9, 980
	add.n	a9, a1, a9
	s8i	a8, a9, 0
	l32i	a8, a1, 76
	movi	a9, 979
	add.n	a9, a1, a9
	s8i	a8, a9, 0
	l32i	a8, a1, 80
	movi	a9, 978
	add.n	a9, a1, a9
	s8i	a8, a9, 0
	l32i	a8, a1, 84
	movi	a9, 977
	add.n	a9, a1, a9
	s8i	a8, a9, 0
	movi	a8, 976
	add.n	a8, a1, a8
	s8i	a7, a8, 0
	movi.n	a8, 12
	l32i	a9, a1, 100
	beq	a9, a8, .LBB5_87
	mov.n	a4, a3
.LBB5_87:
	movi	a9, 970
	add.n	a9, a1, a9
	s8i	a4, a9, 0
	l32i	a9, a1, 172
	movi	a10, 969
	add.n	a10, a1, a10
	s8i	a9, a10, 0
	l32i	a9, a1, 176
	movi	a10, 968
	add.n	a10, a1, a10
	s8i	a9, a10, 0
	l32i	a9, a1, 184
	addi.n	a9, a9, -1
	movi.n	a10, 7
	bgeu	a10, a9, .LBB5_88
	j	.LBB5_177
.LBB5_88:
	l32i	a10, a1, 180
	add.n	a10, a5, a10
	s32i	a10, a1, 180
	addi	a10, a2, 96
	s32i	a10, a1, 176
	l32r	a10, .LCPI5_94
	addx4	a9, a9, a10
	l32i.n	a9, a9, 0
	jx	a9
.LBB5_89:
	l32r	a9, .LCPI5_160
	add.n	a9, a5, a9
	l8ui	a9, a9, 0
	s32i	a9, a1, 172
	movi.n	a7, 0
	movi	a9, 338
	add.n	a9, a1, a9
	s8i	a7, a9, 0
	l32i	a9, a1, 92
	l32i.n	a10, a1, 32
	xor	a9, a10, a9
	movi.n	a4, 1
	and	a9, a9, a4
	movi	a11, 337
	add.n	a11, a1, a11
	s8i	a9, a11, 0
	l32i.n	a9, a1, 60
	movi	a11, 336
	add.n	a11, a1, a11
	s8i	a9, a11, 0
	and	a9, a10, a4
	beq	a9, a7, .LBB5_91
	movi.n	a8, 20
.LBB5_91:
	movi	a10, 304
	add.n	a10, a1, a10
	addi	a10, a10, 0
	s32i	a10, a1, 168
	add.n	a8, a10, a8
	s32i.n	a4, a8, 0
	s32i	a7, a1, 328
	beq	a9, a7, .LBB5_92
	j	.LBB5_146
.LBB5_92:
	mov.n	a8, a7
	j	.LBB5_147
.LBB5_93:
	movi	a4, 253
.LBB5_94:
	j	.LBB5_96
.LBB5_95:
	s32i.n	a6, a1, 4
	s32i.n	a7, a1, 8
	mov.n	a4, a5
	l32i.n	a8, a1, 36
	_slli	a8, a8, 8
	l32i.n	a9, a1, 40
	or	a8, a8, a9
	l32i.n	a9, a1, 44
	_slli	a9, a9, 16
	or	a5, a8, a9
	movi	a8, 536
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	movi	a9, 240
	addmi	a9, a9, 16128
	add.n	a9, a1, a9
	s8i	a8, a9, 0
	l32i	a8, a1, 532
	movi	a9, 236
	addmi	a9, a9, 16128
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32i	a8, a1, 528
	movi	a9, 232
	addmi	a9, a9, 16128
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32i	a8, a1, 524
	movi	a9, 228
	addmi	a9, a9, 16128
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32i	a8, a1, 520
	movi	a9, 224
	addmi	a9, a9, 16128
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32i	a8, a1, 560
	s32i	a8, a1, 456
	movi	a8, 564
	add.n	a8, a1, a8
	l16ui	a8, a8, 0
	s16i	a8, a1, 460
	movi	a8, 248
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	movi	a9, 152
	addmi	a9, a9, 16128
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	movi	a8, 252
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	movi	a9, 156
	addmi	a9, a9, 16128
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	movi.n	a8, 0
	addmi	a8, a8, 16384
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	movi	a9, 160
	addmi	a9, a9, 16128
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	movi.n	a8, 4
	addmi	a8, a8, 16384
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	movi	a9, 164
	addmi	a9, a9, 16128
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	movi.n	a8, 8
	addmi	a8, a8, 16384
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	movi	a9, 168
	addmi	a9, a9, 16128
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	movi.n	a8, 12
	addmi	a8, a8, 16384
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	movi	a9, 172
	addmi	a9, a9, 16128
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	movi.n	a8, 16
	addmi	a8, a8, 16384
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	movi	a9, 176
	addmi	a9, a9, 16128
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	movi.n	a8, 20
	addmi	a8, a8, 16384
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	movi	a9, 180
	addmi	a9, a9, 16128
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	movi	a8, 304
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi	a8, 577
	add.n	a8, a1, a8
	addi	a11, a8, 0
	mov.n	a7, a12
	movi	a12, 151
	l32r	a8, .LCPI5_34
	callx8	a8
	movi.n	a8, 48
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi	a8, 112
	addmi	a8, a8, 15872
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi.n	a12, 56
	l32r	a8, .LCPI5_35
	callx8	a8
	l32i	a8, a1, 124
	l32i	a9, a1, 176
	s32i.n	a9, a8, 0
	l32i	a9, a1, 172
	s32i.n	a9, a8, 4
	l32i	a8, a1, 120
	s32i.n	a7, a8, 0
	movi.n	a8, 0
	l32i	a9, a1, 128
	s8i	a8, a9, 0
	l32i	a9, a1, 100
	s8i	a8, a9, 0
	l32i	a8, a1, 108
	l32i	a9, a1, 104
	s16i	a9, a8, 0
	movi.n	a8, 1
	l32i	a9, a1, 180
	s32i.n	a8, a9, 0
	l32i	a8, a1, 140
	l32i	a9, a1, 112
	s32i.n	a8, a9, 0
	l32i	a8, a1, 144
	l32i	a9, a1, 116
	s8i	a8, a9, 0
	movi	a8, 200
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	l32i	a9, a1, 132
	s8i	a8, a9, 0
	movi	a8, 201
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s8i	a8, a9, 1
	movi	a8, 202
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s8i	a8, a9, 2
	movi	a8, 203
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s8i	a8, a9, 3
	movi	a8, 204
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s8i	a8, a9, 4
	movi	a8, 205
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s8i	a8, a9, 5
	movi	a8, 206
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s8i	a8, a9, 6
.LBB5_96:
	movi	a8, 253
	l32i	a3, a1, 140
	l32i	a6, a1, 148
	beq	a4, a8, .LBB5_97
	j	.LBB5_67
.LBB5_97:
	l32i	a8, a1, 152
	l32i	a9, a1, 64
	s8i	a8, a9, 0
	movi.n	a7, 0
	movi.n	a8, 1
	and	a2, a7, a8
	retw.n
.LBB5_98:
	movi	a8, 152
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	addi	a6, a8, 0
	movi	a8, 208
	add.n	a8, a1, a8
	addi	a4, a8, 0
	movi	a3, 96
	l32r	a8, .LCPI5_116
	mov.n	a10, a6
	mov.n	a11, a4
	mov.n	a12, a3
	callx8	a8
	movi	a8, 112
	addmi	a8, a8, 15872
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi	a8, 728
	add.n	a8, a1, a8
	addi	a2, a8, 0
	movi.n	a14, 0
	l32r	a8, .LCPI5_117
	l32i	a7, a1, 180
	mov.n	a11, a7
	mov.n	a12, a2
	mov.n	a13, a6
	s32i	a14, a1, 176
	callx8	a8
	movi	a8, 152
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	addi	a6, a8, 0
	l32r	a8, .LCPI5_118
	mov.n	a10, a6
	mov.n	a11, a4
	mov.n	a12, a3
	callx8	a8
	movi	a8, 208
	addmi	a8, a8, 15872
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi.n	a14, 1
	l32r	a8, .LCPI5_119
	mov.n	a11, a7
	mov.n	a12, a2
	mov.n	a13, a6
	s32i	a14, a1, 172
	callx8	a8
	l32r	a8, .LCPI5_104
	add.n	a2, a5, a8
	l32i.n	a8, a2, 4
	l32i.n	a9, a2, 0
	and	a8, a9, a8
	bnei	a8, -1, .LBB5_99
	j	.LBB5_176
.LBB5_99:
	l32r	a8, .LCPI5_120
	add.n	a11, a5, a8
	l32i.n	a8, a11, 4
	l32r	a9, .LCPI5_121
	add.n	a12, a5, a9
	l32i.n	a9, a12, 4
	l32r	a10, .LCPI5_122
	add.n	a15, a5, a10
	l32i.n	a10, a15, 4
	l32r	a13, .LCPI5_123
	add.n	a7, a5, a13
	l32i.n	a13, a7, 4
	l32r	a14, .LCPI5_124
	add.n	a6, a5, a14
	l32i.n	a14, a6, 4
	l32i	a4, a1, 176
	movi	a3, 228
	addmi	a3, a3, 8192
	add.n	a3, a1, a3
	s32i.n	a4, a3, 0
	l32i.n	a11, a11, 0
	l32i.n	a12, a12, 0
	s32i	a15, a1, 168
	l32i.n	a15, a15, 0
	s32i	a7, a1, 164
	l32i.n	a7, a7, 0
	s32i	a6, a1, 160
	l32i.n	a6, a6, 0
	movi	a3, 224
	addmi	a3, a3, 8192
	add.n	a3, a1, a3
	s32i.n	a4, a3, 0
	movi	a3, 220
	addmi	a3, a3, 8192
	add.n	a3, a1, a3
	s32i.n	a4, a3, 0
	movi	a3, 216
	addmi	a3, a3, 8192
	add.n	a3, a1, a3
	s32i.n	a4, a3, 0
	movi	a3, 200
	addmi	a3, a3, 8192
	add.n	a3, a1, a3
	s32i.n	a4, a3, 0
	movi	a3, 204
	addmi	a3, a3, 8192
	add.n	a3, a1, a3
	s32i.n	a4, a3, 0
	movi	a3, 184
	addmi	a3, a3, 8192
	add.n	a3, a1, a3
	s32i.n	a4, a3, 0
	movi	a3, 188
	addmi	a3, a3, 8192
	add.n	a3, a1, a3
	s32i.n	a4, a3, 0
	movi	a3, 172
	addmi	a3, a3, 8192
	add.n	a3, a1, a3
	s32i.n	a4, a3, 0
	movi	a3, 168
	addmi	a3, a3, 8192
	add.n	a3, a1, a3
	s32i.n	a4, a3, 0
	movi	a3, 164
	addmi	a3, a3, 8192
	add.n	a3, a1, a3
	s32i.n	a4, a3, 0
	movi	a3, 160
	addmi	a3, a3, 8192
	add.n	a3, a1, a3
	s32i.n	a4, a3, 0
	movi	a4, 152
	addmi	a4, a4, 8192
	add.n	a4, a1, a4
	s32i.n	a6, a4, 0
	movi	a4, 156
	addmi	a4, a4, 8192
	add.n	a4, a1, a4
	s32i.n	a14, a4, 0
	movi	a4, 208
	addmi	a4, a4, 8192
	add.n	a4, a1, a4
	s32i.n	a7, a4, 0
	movi	a7, 212
	addmi	a7, a7, 8192
	add.n	a7, a1, a7
	s32i.n	a13, a7, 0
	movi	a13, 192
	addmi	a13, a13, 8192
	add.n	a13, a1, a13
	s32i.n	a6, a13, 0
	movi	a13, 196
	addmi	a13, a13, 8192
	add.n	a13, a1, a13
	s32i.n	a14, a13, 0
	movi	a13, 176
	addmi	a13, a13, 8192
	add.n	a13, a1, a13
	s32i.n	a15, a13, 0
	movi	a13, 180
	addmi	a13, a13, 8192
	add.n	a13, a1, a13
	s32i.n	a10, a13, 0
	movi	a10, 240
	addmi	a10, a10, 8192
	add.n	a10, a1, a10
	s32i.n	a12, a10, 0
	movi	a10, 244
	addmi	a10, a10, 8192
	add.n	a10, a1, a10
	s32i.n	a9, a10, 0
	movi	a9, 232
	addmi	a9, a9, 8192
	add.n	a9, a1, a9
	s32i.n	a11, a9, 0
	movi	a9, 236
	addmi	a9, a9, 8192
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	movi	a8, 304
	add.n	a8, a1, a8
	addi	a6, a8, 0
	movi	a8, 112
	addmi	a8, a8, 15872
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi	a8, 152
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	addi	a12, a8, 0
	l32r	a8, .LCPI5_125
	mov.n	a10, a6
	callx8	a8
	l32r	a8, .LCPI5_126
	add.n	a11, a5, a8
	movi.n	a8, 48
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	addi	a10, a8, 0
	l32r	a8, .LCPI5_127
	mov.n	a12, a6
	callx8	a8
	movi.n	a8, 52
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l32i.n	a9, a8, 0
	movi.n	a8, 48
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	and	a9, a8, a9
	bnei	a9, -1, .LBB5_100
	j	.LBB5_176
.LBB5_100:
	l32i	a9, a1, 172
	and	a8, a8, a9
	bnez	a8, .LBB5_101
	j	.LBB5_176
.LBB5_101:
	movi.n	a8, 58
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	_slli	a8, a8, 8
	movi.n	a9, 57
	addmi	a9, a9, 16128
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	or	a8, a8, a9
	movi.n	a9, 59
	addmi	a9, a9, 16128
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 16
	movi.n	a10, 60
	addmi	a10, a10, 16128
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	_slli	a10, a10, 24
	or	a9, a10, a9
	or	a8, a9, a8
	s32i	a8, a1, 148
	movi.n	a8, 62
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	_slli	a8, a8, 8
	movi.n	a9, 61
	addmi	a9, a9, 16128
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	or	a8, a8, a9
	movi.n	a9, 63
	addmi	a9, a9, 16128
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 16
	or	a8, a8, a9
	s32i	a8, a1, 144
	movi.n	a8, 84
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 132
	movi.n	a8, 80
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 128
	movi.n	a8, 56
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 124
	l32r	a8, .LCPI5_128
	add.n	a11, a5, a8
	l32i.n	a8, a11, 4
	l32r	a9, .LCPI5_129
	add.n	a12, a5, a9
	l32i.n	a9, a12, 4
	l32r	a10, .LCPI5_130
	add.n	a15, a5, a10
	l32i.n	a10, a15, 4
	l32r	a13, .LCPI5_131
	add.n	a7, a5, a13
	l32i.n	a13, a7, 4
	l32r	a14, .LCPI5_132
	add.n	a6, a5, a14
	l32i.n	a14, a6, 4
	l32i	a4, a1, 176
	movi	a3, 228
	addmi	a3, a3, 8192
	add.n	a3, a1, a3
	s32i.n	a4, a3, 0
	l32i.n	a11, a11, 0
	l32i.n	a12, a12, 0
	s32i	a15, a1, 140
	l32i.n	a15, a15, 0
	s32i	a7, a1, 136
	l32i.n	a7, a7, 0
	s32i	a6, a1, 120
	l32i.n	a6, a6, 0
	movi	a3, 224
	addmi	a3, a3, 8192
	add.n	a3, a1, a3
	s32i.n	a4, a3, 0
	movi	a3, 220
	addmi	a3, a3, 8192
	add.n	a3, a1, a3
	s32i.n	a4, a3, 0
	movi	a3, 216
	addmi	a3, a3, 8192
	add.n	a3, a1, a3
	s32i.n	a4, a3, 0
	movi	a3, 200
	addmi	a3, a3, 8192
	add.n	a3, a1, a3
	s32i.n	a4, a3, 0
	movi	a3, 204
	addmi	a3, a3, 8192
	add.n	a3, a1, a3
	s32i.n	a4, a3, 0
	movi	a3, 184
	addmi	a3, a3, 8192
	add.n	a3, a1, a3
	s32i.n	a4, a3, 0
	movi	a3, 188
	addmi	a3, a3, 8192
	add.n	a3, a1, a3
	s32i.n	a4, a3, 0
	movi	a3, 172
	addmi	a3, a3, 8192
	add.n	a3, a1, a3
	s32i.n	a4, a3, 0
	movi	a3, 168
	addmi	a3, a3, 8192
	add.n	a3, a1, a3
	s32i.n	a4, a3, 0
	movi	a3, 164
	addmi	a3, a3, 8192
	add.n	a3, a1, a3
	s32i.n	a4, a3, 0
	movi	a3, 160
	addmi	a3, a3, 8192
	add.n	a3, a1, a3
	s32i.n	a4, a3, 0
	movi	a4, 152
	addmi	a4, a4, 8192
	add.n	a4, a1, a4
	s32i.n	a6, a4, 0
	movi	a4, 156
	addmi	a4, a4, 8192
	add.n	a4, a1, a4
	s32i.n	a14, a4, 0
	movi	a4, 208
	addmi	a4, a4, 8192
	add.n	a4, a1, a4
	s32i.n	a7, a4, 0
	movi	a7, 212
	addmi	a7, a7, 8192
	add.n	a7, a1, a7
	s32i.n	a13, a7, 0
	movi	a13, 192
	addmi	a13, a13, 8192
	add.n	a13, a1, a13
	s32i.n	a6, a13, 0
	movi	a13, 196
	addmi	a13, a13, 8192
	add.n	a13, a1, a13
	s32i.n	a14, a13, 0
	movi	a13, 176
	addmi	a13, a13, 8192
	add.n	a13, a1, a13
	s32i.n	a15, a13, 0
	movi	a13, 180
	addmi	a13, a13, 8192
	add.n	a13, a1, a13
	s32i.n	a10, a13, 0
	movi	a10, 240
	addmi	a10, a10, 8192
	add.n	a10, a1, a10
	s32i.n	a12, a10, 0
	movi	a10, 244
	addmi	a10, a10, 8192
	add.n	a10, a1, a10
	s32i.n	a9, a10, 0
	movi	a9, 232
	addmi	a9, a9, 8192
	add.n	a9, a1, a9
	s32i.n	a11, a9, 0
	movi	a9, 236
	addmi	a9, a9, 8192
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	movi	a8, 304
	add.n	a8, a1, a8
	addi	a6, a8, 0
	movi	a8, 208
	addmi	a8, a8, 15872
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi	a8, 152
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	addi	a12, a8, 0
	l32r	a8, .LCPI5_133
	mov.n	a10, a6
	callx8	a8
	l32r	a8, .LCPI5_134
	add.n	a11, a5, a8
	movi.n	a8, 48
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	addi	a10, a8, 0
	l32r	a8, .LCPI5_135
	mov.n	a12, a6
	callx8	a8
	movi.n	a7, 8
	ssl	a7
	l32i	a8, a1, 148
	l32i	a9, a1, 144
	src	a8, a9, a8
	s32i	a8, a1, 144
	movi.n	a8, 52
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l32i.n	a9, a8, 0
	movi.n	a8, 48
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	and	a9, a8, a9
	bnei	a9, -1, .LBB5_102
	j	.LBB5_176
.LBB5_102:
	l32i	a9, a1, 172
	and	a8, a8, a9
	bnez	a8, .LBB5_103
	j	.LBB5_176
.LBB5_103:
	movi.n	a8, 58
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 108
	movi.n	a8, 57
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l8ui	a4, a8, 0
	movi.n	a8, 59
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 104
	movi.n	a8, 60
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 100
	movi.n	a8, 62
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 96
	movi.n	a8, 61
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 116
	movi.n	a8, 63
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 112
	movi.n	a8, 84
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 92
	movi.n	a8, 80
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	s32i	a8, a1, 88
	movi.n	a8, 56
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 84
	movi	a8, 152
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	addi	a6, a8, 0
	movi	a8, 728
	add.n	a8, a1, a8
	addi	a12, a8, 0
	movi	a8, 208
	add.n	a8, a1, a8
	addi	a13, a8, 0
	l32r	a8, .LCPI5_136
	mov.n	a10, a6
	l32i	a11, a1, 180
	callx8	a8
	l32r	a8, .LCPI5_137
	mov.n	a10, a6
	callx8	a8
	mov.n	a6, a10
	l32r	a8, .LCPI5_5
	s32i	a11, a1, 180
	and	a8, a11, a8
	l32r	a9, .LCPI5_7
	l32i	a11, a1, 172
	blt	a9, a8, .LBB5_105
	l32i	a11, a1, 176
.LBB5_105:
	l32i	a10, a1, 172
	l32i	a12, a1, 176
	bne	a6, a12, .LBB5_107
	l32i	a10, a1, 176
.LBB5_107:
	l32i	a12, a1, 108
	_slli	a12, a12, 8
	l32i	a13, a1, 104
	_slli	a13, a13, 16
	l32i	a14, a1, 100
	_slli	a14, a14, 24
	l32i	a15, a1, 96
	_slli	a15, a15, 8
	beq	a8, a9, .LBB5_109
	mov.n	a10, a11
.LBB5_109:
	or	a11, a12, a4
	or	a13, a14, a13
	l32i	a12, a1, 116
	or	a14, a15, a12
	l32i	a12, a1, 112
	_slli	a15, a12, 16
	or	a3, a6, a8
	l32i	a12, a1, 172
	l32i	a4, a1, 176
	beq	a3, a4, .LBB5_111
	l32i	a12, a1, 176
.LBB5_111:
	or	a11, a13, a11
	or	a13, a14, a15
	xor	a8, a8, a9
	or	a8, a6, a8
	l32i	a9, a1, 176
	beq	a8, a9, .LBB5_113
	l32i	a8, a1, 176
	s32i	a8, a1, 172
.LBB5_113:
	l32i	a8, a1, 172
	or	a8, a12, a8
	or	a8, a8, a10
	ssl	a7
	src	a13, a13, a11
	beqz	a8, .LBB5_114
	j	.LBB5_176
.LBB5_114:
	l32i.n	a8, a2, 4
	l32i.n	a9, a2, 0
	and	a8, a9, a8
	bnei	a8, -1, .LBB5_115
	j	.LBB5_176
.LBB5_115:
	l32i	a10, a1, 156
	l32i	a8, a1, 124
	and	a8, a8, a10
	l32i	a9, a1, 148
	_slli	a9, a9, 8
	or	a3, a9, a8
	l32i	a8, a1, 84
	and	a8, a8, a10
	_slli	a9, a11, 8
	or	a12, a9, a8
	l32r	a8, .LCPI5_138
	l32i	a10, a1, 88
	l32i	a11, a1, 92
	callx8	a8
	movi.n	a7, 0
	l32r	a13, .LCPI5_139
	l32r	a8, .LCPI5_140
	mov.n	a12, a7
	callx8	a8
	l32r	a8, .LCPI5_141
	mov.n	a12, a6
	l32i	a4, a1, 180
	mov.n	a13, a4
	callx8	a8
	mov.n	a12, a10
	mov.n	a13, a11
	l32r	a8, .LCPI5_142
	mov.n	a10, a6
	mov.n	a11, a4
	callx8	a8
	l32i	a8, a1, 168
	s32i.n	a10, a8, 0
	s32i.n	a11, a8, 4
	l32i	a8, a1, 164
	s32i.n	a7, a8, 0
	s32i.n	a7, a8, 4
	l32r	a8, .LCPI5_143
	l32i	a10, a1, 128
	l32i	a11, a1, 132
	mov.n	a12, a3
	l32i	a13, a1, 144
	callx8	a8
	l32r	a13, .LCPI5_144
	l32r	a8, .LCPI5_145
	mov.n	a12, a7
	callx8	a8
	l32r	a8, .LCPI5_146
	mov.n	a12, a6
	mov.n	a13, a4
	callx8	a8
	mov.n	a12, a10
	mov.n	a13, a11
	l32r	a8, .LCPI5_147
	mov.n	a10, a6
	mov.n	a11, a4
	callx8	a8
	l32i	a8, a1, 140
	s32i.n	a10, a8, 0
	s32i.n	a11, a8, 4
	l32i	a8, a1, 136
	s32i.n	a7, a8, 0
	s32i.n	a7, a8, 4
	l32r	a8, .LCPI5_148
	add.n	a8, a5, a8
	l8ui	a8, a8, 0
	beqi	a8, 1, .LBB5_116
	j	.LBB5_177
.LBB5_116:
	l32r	a8, .LCPI5_149
	add.n	a8, a5, a8
	l8ui	a8, a8, 0
	addi.n	a8, a8, -1
	l32i	a9, a1, 156
	and	a8, a8, a9
	movi.n	a9, 1
	bgeu	a9, a8, .LBB5_117
	j	.LBB5_177
.LBB5_117:
	l32r	a12, .LCPI5_150
	l32r	a13, .LCPI5_151
	l32r	a8, .LCPI5_152
	callx8	a8
	l32i	a8, a1, 140
	s32i.n	a10, a8, 0
	s32i.n	a11, a8, 4
	l32i	a9, a1, 160
	s32i.n	a7, a9, 0
	l32r	a8, .LCPI5_153
	s32i.n	a8, a9, 4
	l32i	a9, a1, 120
	s32i.n	a7, a9, 0
	s32i.n	a8, a9, 4
	j	.LBB5_177
.LBB5_118:
	l32r	a8, .LCPI5_104
	add.n	a7, a5, a8
	l32i.n	a8, a7, 4
	l32i.n	a9, a7, 0
	and	a8, a9, a8
	beqi	a8, -1, .LBB5_119
	j	.LBB5_176
.LBB5_119:
	movi.n	a11, 0
	movi.n	a8, 24
	addmi	a8, a8, 8448
	add.n	a8, a1, a8
	s8i	a11, a8, 0
	movi	a8, 152
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi.n	a12, 72
	l32r	a8, .LCPI5_162
	callx8	a8
	l32i.n	a8, a1, 60
	movi.n	a9, 16
	addmi	a9, a9, 8448
	add.n	a9, a1, a9
	s8i	a8, a9, 0
	movi.n	a8, 1
	l32i.n	a9, a1, 12
	and	a9, a9, a8
	l32i.n	a12, a1, 20
	l32i.n	a13, a1, 16
	beqz	a9, .LBB5_121
	l32i.n	a9, a1, 48
	and	a8, a9, a8
	l32i.n	a12, a1, 28
	l32i.n	a13, a1, 24
	bnez	a8, .LBB5_121
	j	.LBB5_176
.LBB5_121:
	l32r	a8, .LCPI5_160
	add.n	a8, a5, a8
	l8ui	a14, a8, 0
	movi	a8, 152
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi.n	a2, 0
	movi	a8, 188
	add.n	a8, a1, a8
	addi	a15, a8, 0
	l32r	a8, .LCPI5_163
	mov.n	a11, a2
	callx8	a8
	l32i	a9, a1, 156
	and	a8, a10, a9
	beq	a8, a9, .LBB5_122
	j	.LBB5_176
.LBB5_122:
	l32i.n	a8, a1, 48
	s32i.n	a8, a7, 0
	s32i.n	a6, a7, 4
	l32r	a8, .LCPI5_164
	add.n	a8, a5, a8
	l32i.n	a9, a1, 20
	s32i.n	a9, a8, 0
	l32i.n	a9, a1, 16
	s32i.n	a9, a8, 4
	l32r	a8, .LCPI5_165
	add.n	a8, a5, a8
	l32i.n	a9, a1, 28
	s32i.n	a9, a8, 0
	l32i.n	a9, a1, 24
	s32i.n	a9, a8, 4
	l32r	a8, .LCPI5_166
	add.n	a10, a5, a8
	movi	a8, 560
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi.n	a12, 17
	l32r	a8, .LCPI5_167
	callx8	a8
	l32r	a8, .LCPI5_168
	add.n	a8, a5, a8
	l32i.n	a9, a1, 32
	s8i	a9, a8, 0
	l32r	a8, .LCPI5_169
	add.n	a8, a5, a8
	movi	a9, 552
	add.n	a9, a1, a9
	l16ui	a9, a9, 0
	s16i	a9, a8, 0
	movi	a9, 554
	add.n	a9, a1, a9
	l16ui	a9, a9, 0
	s16i	a9, a8, 2
	movi	a9, 556
	add.n	a9, a1, a9
	l16ui	a9, a9, 0
	s16i	a9, a8, 4
	l32r	a8, .LCPI5_170
	add.n	a10, a5, a8
	movi	a8, 520
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi.n	a12, 32
	l32r	a8, .LCPI5_171
	callx8	a8
	l32r	a8, .LCPI5_154
	add.n	a8, a5, a8
	l32i.n	a9, a1, 12
	s8i	a9, a8, 0
	l32r	a8, .LCPI5_172
	add.n	a10, a5, a8
	movi	a8, 577
	add.n	a8, a1, a8
	addi	a6, a8, 0
	movi	a12, 151
	l32r	a8, .LCPI5_173
	mov.n	a11, a6
	callx8	a8
	l32r	a8, .LCPI5_174
	add.n	a10, a5, a8
	movi	a8, 464
	add.n	a8, a1, a8
	addi	a3, a8, 0
	movi.n	a7, 56
	l32r	a8, .LCPI5_175
	mov.n	a11, a3
	mov.n	a12, a7
	callx8	a8
	l32r	a8, .LCPI5_176
	add.n	a8, a5, a8
	l32i.n	a9, a1, 4
	s32i.n	a9, a8, 4
	l32i.n	a9, a1, 8
	s32i.n	a9, a8, 0
	l32r	a8, .LCPI5_122
	add.n	a10, a5, a8
	addi	a11, a6, 95
	l32r	a8, .LCPI5_177
	mov.n	a12, a7
	callx8	a8
	l32r	a8, .LCPI5_130
	add.n	a10, a5, a8
	l32r	a8, .LCPI5_178
	mov.n	a11, a3
	mov.n	a12, a7
	callx8	a8
	l32r	a8, .LCPI5_126
	add.n	a10, a5, a8
	movi	a8, 152
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi	a12, 136
	l32r	a8, .LCPI5_179
	callx8	a8
	l32r	a8, .LCPI5_134
	add.n	a10, a5, a8
	movi.n	a12, 72
	l32r	a8, .LCPI5_180
	mov.n	a11, a2
	callx8	a8
	l32r	a8, .LCPI5_181
	add.n	a8, a5, a8
	s8i	a2, a8, 0
	l32r	a8, .LCPI5_182
	add.n	a8, a5, a8
	l32i.n	a9, a1, 60
	s8i	a9, a8, 0
	j	.LBB5_177
.LBB5_123:
	l32r	a8, .LCPI5_104
	add.n	a11, a5, a8
	l32i.n	a8, a11, 4
	l32i.n	a9, a11, 0
	and	a8, a9, a8
	bnei	a8, -1, .LBB5_124
	j	.LBB5_176
.LBB5_124:
	l32r	a8, .LCPI5_154
	add.n	a8, a5, a8
	l8ui	a8, a8, 0
	bnez	a8, .LBB5_125
	j	.LBB5_154
.LBB5_125:
	movi	a8, 152
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi.n	a12, 88
	l32r	a8, .LCPI5_155
	callx8	a8
	movi	a8, 235
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	l8ui	a11, a8, 0
	bltui	a11, 6, .LBB5_126
	j	.LBB5_183
.LBB5_126:
	movi	a8, 233
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	movi.n	a9, 1
	and	a10, a8, a9
	movi.n	a8, 0
	beq	a10, a8, .LBB5_127
	j	.LBB5_156
.LBB5_127:
	mov.n	a9, a8
	j	.LBB5_157
.LBB5_128:
	l32i	a8, a1, 180
	l32i.n	a8, a8, 0
	movi.n	a9, 1
	and	a8, a8, a9
	bnez	a8, .LBB5_129
	j	.LBB5_176
.LBB5_129:
	l32r	a8, .LCPI5_95
	add.n	a11, a5, a8
	movi	a8, 248
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	addi	a6, a8, 0
	movi.n	a12, 48
	l32r	a8, .LCPI5_96
	mov.n	a10, a6
	callx8	a8
	movi.n	a8, 0
	movi	a9, 156
	addmi	a9, a9, 8192
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	movi	a9, 152
	addmi	a9, a9, 8192
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	movi	a8, 728
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi	a8, 208
	add.n	a8, a1, a8
	addi	a12, a8, 0
	movi	a8, 152
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	addi	a14, a8, 0
	l32r	a8, .LCPI5_97
	j	.LBB5_135
.LBB5_130:
	l32r	a8, .LCPI5_108
	add.n	a8, a5, a8
	l32r	a9, .LCPI5_109
	l32i.n	a10, a9, 20
	s32i.n	a10, a8, 20
	l32i.n	a10, a9, 16
	s32i.n	a10, a8, 16
	l32i.n	a10, a9, 12
	s32i.n	a10, a8, 12
	l32i.n	a10, a9, 8
	s32i.n	a10, a8, 8
	l32i.n	a10, a9, 4
	s32i.n	a10, a8, 4
	l32i.n	a9, a9, 0
	j	.LBB5_155
.LBB5_131:
	l32i	a9, a1, 180
	l32i.n	a8, a9, 4
	l32i.n	a9, a9, 0
	or	a8, a9, a8
	bnez	a8, .LBB5_132
	j	.LBB5_177
.LBB5_132:
	l32r	a8, .LCPI5_108
	add.n	a8, a5, a8
	l32r	a9, .LCPI5_109
	l32i.n	a10, a9, 20
	s32i.n	a10, a8, 20
	l32i.n	a10, a9, 16
	s32i.n	a10, a8, 16
	l32i.n	a10, a9, 12
	s32i.n	a10, a8, 12
	l32i.n	a10, a9, 8
	s32i.n	a10, a8, 8
	l32i.n	a10, a9, 4
	s32i.n	a10, a8, 4
	l32i.n	a9, a9, 0
	s32i.n	a9, a8, 0
	movi	a8, 152
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	addi	a6, a8, 0
	movi	a8, 728
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi	a12, 256
	l32r	a8, .LCPI5_110
	mov.n	a10, a6
	callx8	a8
	movi	a8, 304
	add.n	a8, a1, a8
	addi	a5, a8, 0
	movi	a8, 208
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi	a12, 96
	l32r	a8, .LCPI5_111
	mov.n	a10, a5
	callx8	a8
	movi	a8, 208
	addmi	a8, a8, 15872
	add.n	a8, a1, a8
	addi	a10, a8, 0
	l32r	a8, .LCPI5_112
	l32i	a11, a1, 180
	mov.n	a12, a6
	mov.n	a13, a5
	callx8	a8
	movi	a8, 212
	addmi	a8, a8, 15872
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	movi	a9, 208
	addmi	a9, a9, 15872
	add.n	a9, a1, a9
	l32i.n	a7, a9, 0
	and	a8, a7, a8
	bnei	a8, -1, .LBB5_133
	j	.LBB5_176
.LBB5_133:
	movi	a8, 216
	addmi	a8, a8, 15872
	add.n	a8, a1, a8
	l8ui	a6, a8, 0
	movi	a8, 208
	addmi	a8, a8, 15872
	add.n	a8, a1, a8
	addi	a8, a8, 0
	addi.n	a11, a8, 9
	movi	a8, 104
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi.n	a12, 47
	l32r	a8, .LCPI5_113
	callx8	a8
	movi.n	a8, 1
	and	a9, a7, a8
	bnez	a9, .LBB5_134
	j	.LBB5_177
.LBB5_134:
	movi	a9, 304
	add.n	a9, a1, a9
	s8i	a6, a9, 0
	movi	a9, 304
	add.n	a9, a1, a9
	addi	a6, a9, 0
	or	a10, a6, a8
	movi	a8, 104
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi.n	a12, 47
	l32r	a8, .LCPI5_114
	callx8	a8
	movi.n	a8, 0
	movi	a9, 156
	addmi	a9, a9, 8192
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	movi	a9, 152
	addmi	a9, a9, 8192
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	movi	a8, 728
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi	a8, 208
	add.n	a8, a1, a8
	addi	a12, a8, 0
	movi	a8, 152
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	addi	a14, a8, 0
	l32r	a8, .LCPI5_115
.LBB5_135:
	l32i	a10, a1, 180
	mov.n	a13, a6
	callx8	a8
	j	.LBB5_175
.LBB5_136:
	movi	a8, 152
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	addi	a6, a8, 0
	movi	a8, 728
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi	a12, 256
	l32r	a8, .LCPI5_98
	mov.n	a10, a6
	callx8	a8
	movi	a8, 304
	add.n	a8, a1, a8
	addi	a2, a8, 0
	movi	a8, 208
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi	a12, 96
	l32r	a8, .LCPI5_99
	mov.n	a10, a2
	callx8	a8
	movi	a8, 208
	addmi	a8, a8, 15872
	add.n	a8, a1, a8
	addi	a10, a8, 0
	l32r	a8, .LCPI5_100
	l32i	a11, a1, 180
	mov.n	a12, a6
	mov.n	a13, a2
	callx8	a8
	movi	a8, 212
	addmi	a8, a8, 15872
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	movi	a9, 208
	addmi	a9, a9, 15872
	add.n	a9, a1, a9
	l32i.n	a4, a9, 0
	and	a8, a4, a8
	bnei	a8, -1, .LBB5_137
	j	.LBB5_176
.LBB5_137:
	movi	a8, 216
	addmi	a8, a8, 15872
	add.n	a8, a1, a8
	l8ui	a7, a8, 0
	movi	a8, 208
	addmi	a8, a8, 15872
	add.n	a8, a1, a8
	addi	a8, a8, 0
	addi.n	a11, a8, 9
	movi	a8, 152
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi.n	a12, 47
	l32r	a8, .LCPI5_101
	callx8	a8
	movi.n	a6, 1
	and	a8, a4, a6
	beqz	a8, .LBB5_176
	movi.n	a8, 0
	l32i	a3, a1, 180
	s32i.n	a8, a3, 4
	s32i.n	a6, a3, 0
	l32r	a8, .LCPI5_95
	add.n	a8, a5, a8
	s8i	a7, a8, 0
	l32r	a8, .LCPI5_102
	add.n	a10, a5, a8
	movi	a8, 152
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi.n	a12, 47
	l32r	a8, .LCPI5_103
	callx8	a8
	l32r	a8, .LCPI5_104
	add.n	a8, a5, a8
	l32i	a9, a1, 92
	s32i.n	a9, a8, 4
	s32i.n	a9, a8, 0
	movi	a8, 152
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi	a8, 728
	add.n	a8, a1, a8
	addi	a12, a8, 0
	movi	a8, 208
	add.n	a8, a1, a8
	addi	a13, a8, 0
	l32r	a8, .LCPI5_105
	mov.n	a11, a3
	callx8	a8
	movi	a8, 156
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	l32i.n	a9, a8, 0
	movi	a8, 152
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	and	a9, a8, a9
	bnei	a9, -1, .LBB5_139
	j	.LBB5_176
.LBB5_139:
	movi	a9, 160
	addmi	a9, a9, 8192
	add.n	a9, a1, a9
	l8ui	a7, a9, 0
	movi	a9, 183
	addmi	a9, a9, 8192
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	movi	a10, 222
	addmi	a10, a10, 16128
	add.n	a10, a1, a10
	s8i	a9, a10, 0
	movi	a9, 182
	addmi	a9, a9, 8192
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 8
	movi	a10, 181
	addmi	a10, a10, 8192
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	or	a9, a9, a10
	movi	a10, 220
	addmi	a10, a10, 16128
	add.n	a10, a1, a10
	s16i	a9, a10, 0
	movi	a9, 178
	addmi	a9, a9, 8192
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 8
	movi	a10, 177
	addmi	a10, a10, 8192
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	or	a9, a9, a10
	movi	a10, 179
	addmi	a10, a10, 8192
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	_slli	a10, a10, 16
	movi	a11, 180
	addmi	a11, a11, 8192
	add.n	a11, a1, a11
	l8ui	a11, a11, 0
	_slli	a11, a11, 24
	or	a10, a11, a10
	or	a9, a10, a9
	movi	a10, 216
	addmi	a10, a10, 16128
	add.n	a10, a1, a10
	s32i.n	a9, a10, 0
	movi	a9, 174
	addmi	a9, a9, 8192
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 8
	movi	a10, 173
	addmi	a10, a10, 8192
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	or	a9, a9, a10
	movi	a10, 175
	addmi	a10, a10, 8192
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	_slli	a10, a10, 16
	movi	a11, 176
	addmi	a11, a11, 8192
	add.n	a11, a1, a11
	l8ui	a11, a11, 0
	_slli	a11, a11, 24
	or	a10, a11, a10
	or	a9, a10, a9
	movi	a10, 212
	addmi	a10, a10, 16128
	add.n	a10, a1, a10
	s32i.n	a9, a10, 0
	movi	a9, 170
	addmi	a9, a9, 8192
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 8
	movi	a10, 169
	addmi	a10, a10, 8192
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	or	a9, a9, a10
	movi	a10, 171
	addmi	a10, a10, 8192
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	_slli	a10, a10, 16
	movi	a11, 172
	addmi	a11, a11, 8192
	add.n	a11, a1, a11
	l8ui	a11, a11, 0
	_slli	a11, a11, 24
	or	a10, a11, a10
	or	a9, a10, a9
	movi	a10, 208
	addmi	a10, a10, 16128
	add.n	a10, a1, a10
	s32i.n	a9, a10, 0
	movi	a9, 166
	addmi	a9, a9, 8192
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 8
	movi	a10, 165
	addmi	a10, a10, 8192
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	or	a9, a9, a10
	movi	a10, 167
	addmi	a10, a10, 8192
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	_slli	a10, a10, 16
	movi	a11, 168
	addmi	a11, a11, 8192
	add.n	a11, a1, a11
	l8ui	a11, a11, 0
	_slli	a11, a11, 24
	or	a10, a11, a10
	or	a9, a10, a9
	movi	a10, 204
	addmi	a10, a10, 16128
	add.n	a10, a1, a10
	s32i.n	a9, a10, 0
	movi	a9, 162
	addmi	a9, a9, 8192
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	_slli	a9, a9, 8
	movi	a10, 161
	addmi	a10, a10, 8192
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	or	a9, a9, a10
	movi	a10, 163
	addmi	a10, a10, 8192
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	_slli	a10, a10, 16
	movi	a11, 164
	addmi	a11, a11, 8192
	add.n	a11, a1, a11
	l8ui	a11, a11, 0
	_slli	a11, a11, 24
	or	a10, a11, a10
	or	a9, a10, a9
	movi	a10, 200
	addmi	a10, a10, 16128
	add.n	a10, a1, a10
	s32i.n	a9, a10, 0
	and	a8, a8, a6
	beqz	a8, .LBB5_176
	movi	a8, 224
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	addi	a5, a8, 0
	or	a10, a5, a6
	movi	a8, 200
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi.n	a12, 23
	l32r	a8, .LCPI5_106
	callx8	a8
	movi	a8, 224
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	s8i	a7, a8, 0
	l32r	a8, .LCPI5_107
	j	.LBB5_153
.LBB5_141:
	l32i	a8, a11, 100
	l32i	a9, a11, 96
	and	a8, a9, a8
	beqi	a8, -1, .LBB5_142
	j	.LBB5_97
.LBB5_142:
	l32r	a8, .LCPI5_51
	add.n	a8, a11, a8
	l8ui	a7, a8, 0
	movi	a8, 728
	add.n	a8, a1, a8
	addi	a4, a8, 0
	movi.n	a12, 80
	l32r	a8, .LCPI5_52
	mov.n	a10, a4
	s32i	a11, a1, 168
	callx8	a8
	movi	a8, 152
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	addi	a10, a8, 0
	l32r	a8, .LCPI5_53
	mov.n	a11, a7
	mov.n	a12, a4
	callx8	a8
	movi	a8, 156
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	l32i.n	a7, a8, 0
	movi	a8, 152
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	l32i.n	a4, a8, 0
	and	a8, a4, a7
	beqi	a8, -1, .LBB5_145
	movi	a8, 160
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	l8ui	a5, a8, 0
	movi	a8, 728
	add.n	a8, a1, a8
	addi	a8, a8, 0
	addi.n	a10, a8, 9
	movi	a8, 152
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	addi	a8, a8, 0
	addi.n	a11, a8, 9
	l32r	a12, .LCPI5_54
	l32r	a8, .LCPI5_55
	callx8	a8
	movi	a8, 736
	add.n	a8, a1, a8
	s8i	a5, a8, 0
	s32i	a7, a1, 732
	s32i	a4, a1, 728
	l32r	a8, .LCPI5_56
	l32i	a9, a1, 168
	add.n	a8, a9, a8
	l8ui	a8, a8, 0
	beqz	a8, .LBB5_162
	movi	a8, 728
	add.n	a8, a1, a8
	addi	a10, a8, 0
	l32r	a8, .LCPI5_57
	callx8	a8
	movi	a8, 255
	and	a9, a10, a8
	bne	a9, a8, .LBB5_145
	j	.LBB5_162
.LBB5_145:
	movi	a4, 253
	j	.LBB5_170
.LBB5_146:
	l32r	a8, .LCPI5_183
.LBB5_147:
	s32i	a8, a1, 320
	s32i	a7, a1, 312
	s32i	a4, a1, 308
	l32i.n	a8, a1, 56
	s32i	a8, a1, 304
	l32i.n	a8, a1, 16
	movi	a9, 172
	addmi	a9, a9, 8192
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32i.n	a8, a1, 20
	movi	a9, 168
	addmi	a9, a9, 8192
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32i.n	a8, a1, 24
	movi	a9, 164
	addmi	a9, a9, 8192
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	l32i.n	a8, a1, 28
	movi	a9, 160
	addmi	a9, a9, 8192
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	movi	a8, 156
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	s32i.n	a6, a8, 0
	l32i.n	a8, a1, 48
	movi	a9, 152
	addmi	a9, a9, 8192
	add.n	a9, a1, a9
	s32i.n	a8, a9, 0
	movi	a8, 152
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	addi	a2, a8, 0
	addi	a10, a2, 24
	movi	a8, 560
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi.n	a12, 17
	l32r	a8, .LCPI5_184
	callx8	a8
	l32i.n	a9, a1, 32
	movi	a8, 193
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	s8i	a9, a8, 0
	movi	a8, 552
	add.n	a8, a1, a8
	l16ui	a8, a8, 0
	movi	a10, 194
	addmi	a10, a10, 8192
	add.n	a10, a1, a10
	s16i	a8, a10, 0
	movi	a8, 554
	add.n	a8, a1, a8
	l16ui	a8, a8, 0
	movi	a10, 196
	addmi	a10, a10, 8192
	add.n	a10, a1, a10
	s16i	a8, a10, 0
	movi	a8, 556
	add.n	a8, a1, a8
	l16ui	a8, a8, 0
	movi	a10, 198
	addmi	a10, a10, 8192
	add.n	a10, a1, a10
	s16i	a8, a10, 0
	l32i	a8, a1, 156
	and	a8, a9, a8
	bne	a8, a7, .LBB5_149
	mov.n	a4, a7
.LBB5_149:
	movi	a8, 136
	mull	a8, a4, a8
	add.n	a8, a5, a8
	l32r	a9, .LCPI5_185
	add.n	a10, a8, a9
	l32r	a8, .LCPI5_186
	mov.n	a11, a2
	l32i	a12, a1, 172
	l32i	a13, a1, 168
	callx8	a8
	l32i	a9, a1, 156
	and	a8, a10, a9
	beq	a8, a9, .LBB5_150
	j	.LBB5_176
.LBB5_150:
	movi	a8, 152
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi	a8, 728
	add.n	a8, a1, a8
	addi	a12, a8, 0
	movi	a8, 208
	add.n	a8, a1, a8
	addi	a13, a8, 0
	l32r	a8, .LCPI5_187
	l32i	a11, a1, 180
	callx8	a8
	movi	a8, 156
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	l32i.n	a9, a8, 0
	movi	a8, 152
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	l32i.n	a8, a8, 0
	and	a9, a8, a9
	bnei	a9, -1, .LBB5_151
	j	.LBB5_176
.LBB5_151:
	movi	a9, 160
	addmi	a9, a9, 8192
	add.n	a9, a1, a9
	l8ui	a9, a9, 0
	movi	a10, 183
	addmi	a10, a10, 8192
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	movi	a11, 110
	addmi	a11, a11, 15872
	add.n	a11, a1, a11
	s8i	a10, a11, 0
	movi	a10, 182
	addmi	a10, a10, 8192
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	_slli	a10, a10, 8
	movi	a11, 181
	addmi	a11, a11, 8192
	add.n	a11, a1, a11
	l8ui	a11, a11, 0
	or	a10, a10, a11
	movi	a11, 108
	addmi	a11, a11, 15872
	add.n	a11, a1, a11
	s16i	a10, a11, 0
	movi	a10, 178
	addmi	a10, a10, 8192
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	_slli	a10, a10, 8
	movi	a11, 177
	addmi	a11, a11, 8192
	add.n	a11, a1, a11
	l8ui	a11, a11, 0
	or	a10, a10, a11
	movi	a11, 179
	addmi	a11, a11, 8192
	add.n	a11, a1, a11
	l8ui	a11, a11, 0
	_slli	a11, a11, 16
	movi	a12, 180
	addmi	a12, a12, 8192
	add.n	a12, a1, a12
	l8ui	a12, a12, 0
	_slli	a12, a12, 24
	or	a11, a12, a11
	or	a10, a11, a10
	movi	a11, 104
	addmi	a11, a11, 15872
	add.n	a11, a1, a11
	s32i.n	a10, a11, 0
	movi	a10, 174
	addmi	a10, a10, 8192
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	_slli	a10, a10, 8
	movi	a11, 173
	addmi	a11, a11, 8192
	add.n	a11, a1, a11
	l8ui	a11, a11, 0
	or	a10, a10, a11
	movi	a11, 175
	addmi	a11, a11, 8192
	add.n	a11, a1, a11
	l8ui	a11, a11, 0
	_slli	a11, a11, 16
	movi	a12, 176
	addmi	a12, a12, 8192
	add.n	a12, a1, a12
	l8ui	a12, a12, 0
	_slli	a12, a12, 24
	or	a11, a12, a11
	or	a10, a11, a10
	movi	a11, 100
	addmi	a11, a11, 15872
	add.n	a11, a1, a11
	s32i.n	a10, a11, 0
	movi	a10, 170
	addmi	a10, a10, 8192
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	_slli	a10, a10, 8
	movi	a11, 169
	addmi	a11, a11, 8192
	add.n	a11, a1, a11
	l8ui	a11, a11, 0
	or	a10, a10, a11
	movi	a11, 171
	addmi	a11, a11, 8192
	add.n	a11, a1, a11
	l8ui	a11, a11, 0
	_slli	a11, a11, 16
	movi	a12, 172
	addmi	a12, a12, 8192
	add.n	a12, a1, a12
	l8ui	a12, a12, 0
	_slli	a12, a12, 24
	or	a11, a12, a11
	or	a10, a11, a10
	movi	a11, 96
	addmi	a11, a11, 15872
	add.n	a11, a1, a11
	s32i.n	a10, a11, 0
	movi	a10, 166
	addmi	a10, a10, 8192
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	_slli	a10, a10, 8
	movi	a11, 165
	addmi	a11, a11, 8192
	add.n	a11, a1, a11
	l8ui	a11, a11, 0
	or	a10, a10, a11
	movi	a11, 167
	addmi	a11, a11, 8192
	add.n	a11, a1, a11
	l8ui	a11, a11, 0
	_slli	a11, a11, 16
	movi	a12, 168
	addmi	a12, a12, 8192
	add.n	a12, a1, a12
	l8ui	a12, a12, 0
	_slli	a12, a12, 24
	or	a11, a12, a11
	or	a10, a11, a10
	movi.n	a11, 92
	addmi	a11, a11, 15872
	add.n	a11, a1, a11
	s32i.n	a10, a11, 0
	movi	a10, 162
	addmi	a10, a10, 8192
	add.n	a10, a1, a10
	l8ui	a10, a10, 0
	_slli	a10, a10, 8
	movi	a11, 161
	addmi	a11, a11, 8192
	add.n	a11, a1, a11
	l8ui	a11, a11, 0
	or	a10, a10, a11
	movi	a11, 163
	addmi	a11, a11, 8192
	add.n	a11, a1, a11
	l8ui	a11, a11, 0
	_slli	a11, a11, 16
	movi	a12, 164
	addmi	a12, a12, 8192
	add.n	a12, a1, a12
	l8ui	a12, a12, 0
	_slli	a12, a12, 24
	or	a11, a12, a11
	or	a10, a11, a10
	movi.n	a11, 88
	addmi	a11, a11, 15872
	add.n	a11, a1, a11
	s32i.n	a10, a11, 0
	movi.n	a10, 1
	and	a8, a8, a10
	beqz	a8, .LBB5_177
	movi	a8, 152
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	s8i	a9, a8, 0
	movi	a8, 152
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	addi	a5, a8, 0
	or	a10, a5, a10
	movi.n	a8, 88
	addmi	a8, a8, 15872
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi.n	a12, 23
	l32r	a8, .LCPI5_188
	callx8	a8
	l32r	a8, .LCPI5_189
.LBB5_153:
	l32i	a10, a1, 176
	mov.n	a11, a5
	callx8	a8
	j	.LBB5_175
.LBB5_154:
	l32r	a8, .LCPI5_122
	add.n	a8, a5, a8
	movi.n	a9, 0
	s32i.n	a9, a8, 12
	s32i.n	a9, a8, 8
	s32i.n	a9, a8, 4
.LBB5_155:
	s32i.n	a9, a8, 0
	j	.LBB5_177
.LBB5_156:
	l32r	a9, .LCPI5_153
.LBB5_157:
	beqz	a11, .LBB5_174
	_slli	a7, a11, 3
	movi	a8, 152
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	addi	a8, a8, 0
	addi	a6, a8, 32
	beqz	a10, .LBB5_172
	l32r	a9, .LCPI5_153
	movi.n	a8, 0
	l32r	a4, .LCPI5_159
.LBB5_160:
	l32i.n	a12, a6, 0
	l32i.n	a13, a6, 4
	mov.n	a10, a8
	mov.n	a11, a9
	callx8	a4
	mov.n	a8, a10
	mov.n	a9, a11
	addi	a7, a7, -8
	addi.n	a6, a6, 8
	bnez	a7, .LBB5_160
	j	.LBB5_174
.LBB5_161:
	movi.n	a11, 64
	l32r	a12, .LCPI5_37
	l32r	a8, .LCPI5_38
	callx8	a8
.LBB5_162:
	l32r	a8, .LCPI5_51
	l32i	a9, a1, 168
	add.n	a8, a9, a8
	l8ui	a11, a8, 0
	movi	a8, 152
	addmi	a8, a8, 8192
	add.n	a8, a1, a8
	addi	a10, a8, 0
	l32r	a8, .LCPI5_58
	callx8	a8
	l32r	a8, .LCPI5_59
	add.n	a8, a2, a8
	l32i.n	a9, a8, 0
	addi.n	a10, a9, 1
	movi.n	a9, 0
	s32i.n	a10, a1, 28
	bne	a10, a9, .LBB5_164
	movi.n	a9, 1
.LBB5_164:
	l32i.n	a10, a8, 4
	add.n	a10, a10, a9
	l32i.n	a9, a1, 28
	s32i.n	a10, a1, 24
	or	a9, a9, a10
	movi	a4, 253
	beqz	a9, .LBB5_170
	movi	a9, 164
	addmi	a9, a9, 8192
	add.n	a9, a1, a9
	l32i.n	a9, a9, 0
	s32i	a9, a1, 164
	movi	a9, 160
	addmi	a9, a9, 8192
	add.n	a9, a1, a9
	l32i.n	a9, a9, 0
	s32i	a9, a1, 136
	movi	a9, 152
	addmi	a9, a9, 8192
	add.n	a9, a1, a9
	l32i.n	a7, a9, 0
	l32i.n	a9, a1, 28
	s32i.n	a9, a8, 0
	l32i.n	a9, a1, 24
	s32i.n	a9, a8, 4
	l32i	a9, a1, 168
	l32i.n	a8, a9, 0
	l32i.n	a9, a9, 4
	and	a8, a8, a9
	bnei	a8, -1, .LBB5_166
	j	.LBB5_170
.LBB5_166:
	l32r	a8, .LCPI5_27
	l32i	a9, a1, 168
	add.n	a8, a9, a8
	l8ui	a8, a8, 0
	l32i	a9, a1, 184
	bne	a8, a9, .LBB5_170
	l32r	a8, .LCPI5_28
	l32i	a9, a1, 168
	add.n	a8, a9, a8
	l32i.n	a8, a8, 0
	l32i.n	a9, a1, 48
	bne	a8, a9, .LBB5_170
	l32i	a9, a1, 168
	addi	a10, a9, 96
	l32i.n	a8, a1, 28
	s32i	a8, a9, 88
	movi.n	a8, 0
	s32i	a8, a1, 184
	s32i	a8, a9, 84
	movi.n	a5, 1
	s32i	a5, a9, 80
	l32i.n	a8, a1, 24
	s32i	a8, a9, 92
	l32r	a8, .LCPI5_51
	add.n	a8, a9, a8
	l8ui	a8, a8, 0
	s32i	a8, a1, 168
	movi	a8, 728
	add.n	a8, a1, a8
	addi	a11, a8, 0
	l32r	a12, .LCPI5_60
	l32r	a8, .LCPI5_61
	callx8	a8
	and	a8, a7, a5
	beqz	a8, .LBB5_181
	movi	a8, -450
	and	a8, a3, a8
	or	a14, a8, a5
	l32r	a8, .LCPI5_62
	l32i	a10, a1, 160
	l32i	a11, a1, 168
	l32i	a12, a1, 136
	l32i	a13, a1, 164
	callx8	a8
	movi	a8, 255
	and	a9, a10, a8
	beq	a9, a8, .LBB5_181
.LBB5_170:
.LBB5_171:
	j	.LBB5_94
.LBB5_172:
	movi.n	a8, 0
	l32r	a4, .LCPI5_158
	mov.n	a9, a8
.LBB5_173:
	l32i.n	a12, a6, 0
	l32i.n	a13, a6, 4
	mov.n	a10, a8
	mov.n	a11, a9
	callx8	a4
	mov.n	a8, a10
	mov.n	a9, a11
	addi	a7, a7, -8
	addi.n	a6, a6, 8
	bnez	a7, .LBB5_173
.LBB5_174:
	l32r	a10, .LCPI5_134
	add.n	a10, a5, a10
	l32r	a11, .LCPI5_160
	add.n	a11, a5, a11
	l8ui	a14, a11, 0
	movi.n	a11, 1
	movi	a12, 188
	add.n	a12, a1, a12
	addi	a15, a12, 0
	l32r	a7, .LCPI5_161
	mov.n	a12, a8
	mov.n	a13, a9
	callx8	a7
.LBB5_175:
	l32i	a9, a1, 156
	and	a8, a10, a9
	beq	a8, a9, .LBB5_177
.LBB5_176:
	movi.n	a8, 1
	l32i	a9, a1, 68
	s8i	a8, a9, 0
	l32i	a7, a1, 152
	movi.n	a8, 1
	and	a2, a7, a8
	retw.n
.LBB5_177:
	l32i	a4, a1, 184
.LBB5_178:
	movi	a8, 253
	bne	a4, a8, .LBB5_180
	movi.n	a7, 0
	movi.n	a8, 1
	and	a2, a7, a8
	retw.n
.LBB5_180:
	movi.n	a7, 1
	movi.n	a8, 1
	and	a2, a7, a8
	retw.n
.LBB5_181:
	l32i	a8, a1, 124
	l32i	a9, a1, 176
	s32i.n	a9, a8, 0
	l32i	a9, a1, 172
	s32i.n	a9, a8, 4
	l32i	a8, a1, 120
	s32i.n	a6, a8, 0
	l32i	a8, a1, 128
	l32i	a10, a1, 184
	s8i	a10, a8, 0
	l32i	a8, a1, 100
	s8i	a10, a8, 0
	l32i	a8, a1, 108
	l32i	a9, a1, 104
	s16i	a9, a8, 0
	l32i	a8, a1, 180
	s32i.n	a10, a8, 0
	l32i	a8, a1, 140
	l32i	a9, a1, 112
	s32i.n	a8, a9, 0
	l32i	a8, a1, 144
	l32i	a9, a1, 116
	s8i	a8, a9, 0
	movi	a8, 206
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	l32i	a9, a1, 132
	s8i	a8, a9, 6
	movi	a8, 205
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s8i	a8, a9, 5
	movi	a8, 204
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s8i	a8, a9, 4
	movi	a8, 203
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s8i	a8, a9, 3
	movi	a8, 202
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s8i	a8, a9, 2
	movi	a8, 201
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s8i	a8, a9, 1
	movi	a8, 200
	addmi	a8, a8, 16128
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	s8i	a8, a9, 0
	l32i	a4, a1, 156
	j	.LBB5_171
.LBB5_182:
	movi.n	a11, 64
	l32r	a12, .LCPI5_39
	l32r	a8, .LCPI5_40
	callx8	a8
.LBB5_183:
	movi.n	a10, 0
	movi.n	a12, 5
	l32r	a13, .LCPI5_156
	l32r	a8, .LCPI5_157
	callx8	a8
.LBB5_184:
	movi.n	a11, 8
	l32r	a12, .LCPI5_48
	l32r	a8, .LCPI5_49
	callx8	a8
.Lfunc_end5:
	.size	wanted_layer_registration, .Lfunc_end5-wanted_layer_registration
	.section	.rodata.wanted_layer_registration,"a",@progbits
	.p2align	2, 0x0
.LJTI5_0:
	.word	.LBB5_89
	.word	.LBB5_130
	.word	.LBB5_118
	.word	.LBB5_123
	.word	.LBB5_98
	.word	.LBB5_131
	.word	.LBB5_136
	.word	.LBB5_128

	.literal_position
	.literal .LCPI6_0, _RNvMs0_NtCs9Mx6SmzW0h0_12wanted_round7win_runNtB5_3Run8ordinary
	.section	.rodata.wanted_layer_registration,"a",@progbits
	.section	.text.wanted_run_admit,"ax",@progbits
	.global	wanted_run_admit
	.p2align	2
	.type	wanted_run_admit,@function
wanted_run_admit:
	entry	a1, 2624
	mov.n	a12, a2
	addi	a10, a1, 8
	movi.n	a11, 77
	movi.n	a2, 0
	l32r	a8, .LCPI6_0
	mov.n	a13, a2
	callx8	a8
	l32i.n	a8, a1, 12
	l32i.n	a9, a1, 8
	and	a8, a9, a8
	movi.n	a9, -1
	beq	a8, a9, .LBB6_2
	movi.n	a2, 1
.LBB6_2:
	retw.n
.Lfunc_end6:
	.size	wanted_run_admit, .Lfunc_end6-wanted_run_admit

	.literal_position
	.literal .LCPI7_0, 2584
	.section	.text.wanted_run_admit,"ax",@progbits
	.section	.text.wanted_run_bytes,"ax",@progbits
	.global	wanted_run_bytes
	.p2align	2
	.type	wanted_run_bytes,@function
wanted_run_bytes:
	entry	a1, 32
	l32r	a2, .LCPI7_0
	retw.n
.Lfunc_end7:
	.size	wanted_run_bytes, .Lfunc_end7-wanted_run_bytes

	.literal_position
	.literal .LCPI8_0, _RNvMs0_NtCs9Mx6SmzW0h0_12wanted_round7win_runNtB5_3Run9next_step
	.section	.text.wanted_run_bytes,"ax",@progbits
	.section	.text.wanted_run_next,"ax",@progbits
	.global	wanted_run_next
	.p2align	2
	.type	wanted_run_next,@function
wanted_run_next:
	entry	a1, 176
	mov.n	a11, a2
	addi	a10, a1, 8
	l32r	a8, .LCPI8_0
	callx8	a8
	movi.n	a8, 2
	l32i.n	a9, a1, 8
	xor	a8, a9, a8
	l32i.n	a9, a1, 12
	or	a8, a8, a9
	movi.n	a2, 0
	beq	a8, a2, .LBB8_2
	movi.n	a2, 1
.LBB8_2:
	retw.n
.Lfunc_end8:
	.size	wanted_run_next, .Lfunc_end8-wanted_run_next

	.type	.Lanon.294733439e590bdc01191c1e643d7d20.0,@object
	.section	.rodata.str1.1,"aMS",@progbits,1
.Lanon.294733439e590bdc01191c1e643d7d20.0:
	.asciz	"/Users/xyz/Documents/Codex/2026-11-26/i-want-to-make-a-simulator/outputs/wanted-round/src/text_presentation/resources.rs"
	.size	.Lanon.294733439e590bdc01191c1e643d7d20.0, 121

	.type	.Lanon.294733439e590bdc01191c1e643d7d20.1,@object
	.section	.rodata..Lanon.294733439e590bdc01191c1e643d7d20.1,"a",@progbits
	.p2align	3, 0x0
.Lanon.294733439e590bdc01191c1e643d7d20.1:
	.asciz	"\000\000\000\000\000\000\360?\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000"
	.size	.Lanon.294733439e590bdc01191c1e643d7d20.1, 24

	.type	.Lanon.294733439e590bdc01191c1e643d7d20.2,@object
	.section	.rodata..Lanon.294733439e590bdc01191c1e643d7d20.2,"a",@progbits
	.p2align	2, 0x0
.Lanon.294733439e590bdc01191c1e643d7d20.2:
	.word	.Lanon.294733439e590bdc01191c1e643d7d20.0
	.asciz	"x\000\000\000*\001\000\000/\000\000"
	.size	.Lanon.294733439e590bdc01191c1e643d7d20.2, 16

	.type	.Lanon.294733439e590bdc01191c1e643d7d20.3,@object
	.section	.rodata.str1.1,"aMS",@progbits,1
.Lanon.294733439e590bdc01191c1e643d7d20.3:
	.asciz	"/Users/xyz/Documents/Codex/2026-11-26/i-want-to-make-a-simulator/outputs/wanted-round/src/text_presentation.rs"
	.size	.Lanon.294733439e590bdc01191c1e643d7d20.3, 111

	.type	.Lanon.294733439e590bdc01191c1e643d7d20.4,@object
	.section	.rodata..Lanon.294733439e590bdc01191c1e643d7d20.4,"a",@progbits
	.p2align	2, 0x0
.Lanon.294733439e590bdc01191c1e643d7d20.4:
	.word	.Lanon.294733439e590bdc01191c1e643d7d20.3
	.asciz	"n\000\000\000\347\000\000\000\t\000\000"
	.size	.Lanon.294733439e590bdc01191c1e643d7d20.4, 16

	.type	.Lanon.294733439e590bdc01191c1e643d7d20.5,@object
	.section	.rodata..Lanon.294733439e590bdc01191c1e643d7d20.5,"a",@progbits
.Lanon.294733439e590bdc01191c1e643d7d20.5:
	.byte	120
	.size	.Lanon.294733439e590bdc01191c1e643d7d20.5, 1

	.type	.Lanon.294733439e590bdc01191c1e643d7d20.6,@object
	.section	.rodata..Lanon.294733439e590bdc01191c1e643d7d20.6,"a",@progbits
.Lanon.294733439e590bdc01191c1e643d7d20.6:
	.byte	46
	.size	.Lanon.294733439e590bdc01191c1e643d7d20.6, 1

	.type	.Lanon.294733439e590bdc01191c1e643d7d20.7,@object
	.section	.rodata.cst16,"aM",@progbits,16
	.p2align	3, 0x0
.Lanon.294733439e590bdc01191c1e643d7d20.7:
	.asciz	"\000\000\000\000\000\000\000\000\000\000\000\000\377\377"
	.space	1
	.size	.Lanon.294733439e590bdc01191c1e643d7d20.7, 16

	.type	.Lanon.294733439e590bdc01191c1e643d7d20.8,@object
	.section	.rodata.str1.1,"aMS",@progbits,1
.Lanon.294733439e590bdc01191c1e643d7d20.8:
	.asciz	"/Users/xyz/Documents/Codex/2026-11-26/i-want-to-make-a-simulator/outputs/wanted-round/src/text_presentation/timers.rs"
	.size	.Lanon.294733439e590bdc01191c1e643d7d20.8, 118

	.type	.Lanon.294733439e590bdc01191c1e643d7d20.9,@object
	.section	.rodata..Lanon.294733439e590bdc01191c1e643d7d20.9,"a",@progbits
	.p2align	2, 0x0
.Lanon.294733439e590bdc01191c1e643d7d20.9:
	.word	.Lanon.294733439e590bdc01191c1e643d7d20.8
	.asciz	"u\000\000\000\234\000\000\000\035\000\000"
	.size	.Lanon.294733439e590bdc01191c1e643d7d20.9, 16

	.type	.Lanon.294733439e590bdc01191c1e643d7d20.10,@object
	.section	.rodata..Lanon.294733439e590bdc01191c1e643d7d20.10,"a",@progbits
	.p2align	2, 0x0
.Lanon.294733439e590bdc01191c1e643d7d20.10:
	.word	.Lanon.294733439e590bdc01191c1e643d7d20.8
	.asciz	"u\000\000\000\225\000\000\000\026\000\000"
	.size	.Lanon.294733439e590bdc01191c1e643d7d20.10, 16

	.type	.Lanon.294733439e590bdc01191c1e643d7d20.11,@object
	.section	.rodata..Lanon.294733439e590bdc01191c1e643d7d20.11,"a",@progbits
	.p2align	2, 0x0
.Lanon.294733439e590bdc01191c1e643d7d20.11:
	.word	.Lanon.294733439e590bdc01191c1e643d7d20.8
	.asciz	"u\000\000\000}\000\000\000\r\000\000"
	.size	.Lanon.294733439e590bdc01191c1e643d7d20.11, 16

	.type	.Lanon.294733439e590bdc01191c1e643d7d20.12,@object
	.section	.rodata..Lanon.294733439e590bdc01191c1e643d7d20.12,"a",@progbits
	.p2align	3, 0x0
.Lanon.294733439e590bdc01191c1e643d7d20.12:
	.asciz	"\000\000\000\000\000\000\360?\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\360?\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\360?\000\000\000\000\000\000\000"
	.size	.Lanon.294733439e590bdc01191c1e643d7d20.12, 96

	.ident	"rustc version 1.97.0-nightly (8ea53bcd7 2026-07-08) (1.97.0.0)"
	.section	".note.GNU-stack","",@progbits
