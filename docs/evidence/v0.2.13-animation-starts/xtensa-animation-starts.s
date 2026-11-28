	.file	"wanted_animation_starts_check.dcf6171bffb89d13-cgu.0"
	.literal_position
	.literal .LCPI0_0, 4100
	.literal .LCPI0_1, 4096
	.literal .LCPI0_2, _RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12begin_signalCsiYaEfNL9qCJ_29wanted_animation_starts_check
	.literal .LCPI0_3, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.29
	.literal .LCPI0_4, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI0_5, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.28
	.literal .LCPI0_6, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.text
	.section	.text._RINvMs3_NtCsjJ35ykBksse_12wanted_round16animation_startsINtB6_6StartsKj80_Kj100_E6finishKjc0_INtNtB8_22presentation_instances9InstancesKj300_Kj40_KB16_Kj10_EECsiYaEfNL9qCJ_29wanted_animation_starts_check,"ax",@progbits
	.p2align	2
	.type	_RINvMs3_NtCsjJ35ykBksse_12wanted_round16animation_startsINtB6_6StartsKj80_Kj100_E6finishKjc0_INtNtB8_22presentation_instances9InstancesKj300_Kj40_KB16_Kj10_EECsiYaEfNL9qCJ_29wanted_animation_starts_check,@function
_RINvMs3_NtCsjJ35ykBksse_12wanted_round16animation_startsINtB6_6StartsKj80_Kj100_E6finishKjc0_INtNtB8_22presentation_instances9InstancesKj300_Kj40_KB16_Kj10_EECsiYaEfNL9qCJ_29wanted_animation_starts_check:
	entry	a1, 48
	mov.n	a8, a2
	movi.n	a9, 56
	mull	a9, a3, a9
	add.n	a9, a8, a9
	l32r	a10, .LCPI0_0
	add.n	a10, a9, a10
	l32i.n	a10, a10, 0
	addmi	a7, a9, 4096
	l32i.n	a9, a7, 0
	and	a9, a9, a10
	beqi	a9, -1, .LBB0_14
	l32i.n	a10, a7, 44
	movi.n	a11, 0
	movi.n	a2, 3
	j	.LBB0_3
.LBB0_2:
	addi	a11, a11, 32
	l32r	a9, .LCPI0_1
	beq	a11, a9, .LBB0_8
.LBB0_3:
	add.n	a9, a8, a11
	l32i.n	a12, a9, 4
	l32i.n	a13, a9, 0
	and	a12, a13, a12
	beqi	a12, -1, .LBB0_2
	l32i.n	a12, a9, 24
	bne	a12, a10, .LBB0_2
	l32i.n	a8, a9, 4
	l32i.n	a10, a9, 0
	and	a11, a10, a8
	beqi	a11, -1, .LBB0_15
	l8ui	a11, a9, 30
	movi.n	a5, 6
	and	a12, a11, a5
	movi	a6, 255
	beqz	a12, .LBB0_9
.LBB0_7:
	mov.n	a2, a6
.LBB0_8:
	retw.n
.LBB0_9:
	movi.n	a12, 2
	or	a11, a11, a12
	s8i	a11, a9, 30
	l32i.n	a11, a9, 16
	bnei	a11, 1, .LBB0_8
	l32i.n	a12, a9, 20
	movi.n	a9, 20
	s8i	a9, a7, 50
	or	a8, a10, a8
	bnez	a8, .LBB0_7
	addi	a10, a1, 0
	movi.n	a13, 0
	l32r	a8, .LCPI0_2
	mov.n	a11, a4
	callx8	a8
	l8ui	a8, a1, 0
	bnei	a8, 1, .LBB0_13
	mov.n	a2, a5
	retw.n
.LBB0_13:
	l32i.n	a8, a1, 4
	s32i.n	a8, a7, 28
	movi.n	a8, 1
	s32i.n	a8, a7, 24
	j	.LBB0_7
.LBB0_14:
	l32r	a10, .LCPI0_5
	l32r	a8, .LCPI0_6
	callx8	a8
.LBB0_15:
	l32r	a10, .LCPI0_3
	l32r	a8, .LCPI0_4
	callx8	a8
.Lfunc_end0:
	.size	_RINvMs3_NtCsjJ35ykBksse_12wanted_round16animation_startsINtB6_6StartsKj80_Kj100_E6finishKjc0_INtNtB8_22presentation_instances9InstancesKj300_Kj40_KB16_Kj10_EECsiYaEfNL9qCJ_29wanted_animation_starts_check, .Lfunc_end0-_RINvMs3_NtCsjJ35ykBksse_12wanted_round16animation_startsINtB6_6StartsKj80_Kj100_E6finishKjc0_INtNtB8_22presentation_instances9InstancesKj300_Kj40_KB16_Kj10_EECsiYaEfNL9qCJ_29wanted_animation_starts_check

	.literal_position
	.literal .LCPI1_0, 33912
	.literal .LCPI1_1, 33926
	.literal .LCPI1_2, 24576
	.literal .LCPI1_3, 33924
	.literal .LCPI1_4, 58480
	.literal .LCPI1_5, 58472
	.literal .LCPI1_6, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.62
	.literal .LCPI1_7, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI1_8, 25196
	.literal .LCPI1_9, 25192
	.literal .LCPI1_10, 25180
	.literal .LCPI1_11, 25176
	.literal .LCPI1_12, 25164
	.literal .LCPI1_13, 25160
	.literal .LCPI1_14, 25148
	.literal .LCPI1_15, 25144
	.literal .LCPI1_16, 25132
	.literal .LCPI1_17, 25128
	.literal .LCPI1_18, 25116
	.literal .LCPI1_19, 25112
	.literal .LCPI1_20, 25100
	.literal .LCPI1_21, 25096
	.literal .LCPI1_22, 25084
	.literal .LCPI1_23, 25080
	.literal .LCPI1_24, 25068
	.literal .LCPI1_25, 25064
	.literal .LCPI1_26, 25052
	.literal .LCPI1_27, 25048
	.literal .LCPI1_28, 25036
	.literal .LCPI1_29, 25032
	.literal .LCPI1_30, 25020
	.literal .LCPI1_31, 25016
	.literal .LCPI1_32, 25004
	.literal .LCPI1_33, 25000
	.literal .LCPI1_34, 24988
	.literal .LCPI1_35, 24984
	.literal .LCPI1_36, 24972
	.literal .LCPI1_37, 24968
	.literal .LCPI1_38, 24956
	.literal .LCPI1_39, 24952
	.literal .LCPI1_40, 24940
	.literal .LCPI1_41, 24936
	.literal .LCPI1_42, 24924
	.literal .LCPI1_43, 24920
	.literal .LCPI1_44, 24908
	.literal .LCPI1_45, 24904
	.literal .LCPI1_46, 24892
	.literal .LCPI1_47, 24888
	.literal .LCPI1_48, 24876
	.literal .LCPI1_49, 24872
	.literal .LCPI1_50, 24860
	.literal .LCPI1_51, 24856
	.literal .LCPI1_52, 24844
	.literal .LCPI1_53, 24840
	.literal .LCPI1_54, 24828
	.literal .LCPI1_55, 24824
	.literal .LCPI1_56, 24812
	.literal .LCPI1_57, 24808
	.literal .LCPI1_58, 24796
	.literal .LCPI1_59, 24792
	.literal .LCPI1_60, 24780
	.literal .LCPI1_61, 24776
	.literal .LCPI1_62, 24764
	.literal .LCPI1_63, 24760
	.literal .LCPI1_64, 24748
	.literal .LCPI1_65, 24744
	.literal .LCPI1_66, 24732
	.literal .LCPI1_67, 24728
	.literal .LCPI1_68, 24716
	.literal .LCPI1_69, 24712
	.literal .LCPI1_70, 24700
	.literal .LCPI1_71, 24696
	.literal .LCPI1_72, 24684
	.literal .LCPI1_73, 24680
	.literal .LCPI1_74, 25250
	.literal .LCPI1_75, 25249
	.literal .LCPI1_76, 25248
	.literal .LCPI1_77, 25244
	.literal .LCPI1_78, 25240
	.literal .LCPI1_79, 25236
	.literal .LCPI1_80, 25232
	.literal .LCPI1_81, 25217
	.literal .LCPI1_82, 25216
	.literal .LCPI1_83, 25212
	.literal .LCPI1_84, 25208
	.literal .LCPI1_85, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.63
	.literal .LCPI1_86, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.section	.text._RINvMs3_NtCsjJ35ykBksse_12wanted_round16animation_startsINtB6_6StartsKj80_Kj100_E6finishKjc0_INtNtB8_22presentation_instances9InstancesKj300_Kj40_KB16_Kj10_EECsiYaEfNL9qCJ_29wanted_animation_starts_check,"ax",@progbits
	.section	.text._RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12begin_signalCsiYaEfNL9qCJ_29wanted_animation_starts_check,"ax",@progbits
	.p2align	2
	.type	_RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12begin_signalCsiYaEfNL9qCJ_29wanted_animation_starts_check,@function
_RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12begin_signalCsiYaEfNL9qCJ_29wanted_animation_starts_check:
	entry	a1, 32
	movi.n	a8, 0
	l32r	a10, .LCPI1_0
	l32r	a11, .LCPI1_1
	j	.LBB1_2
.LBB1_1:
	addi	a8, a8, 32
	l32r	a9, .LCPI1_2
	bne	a8, a9, .LBB1_2
	j	.LBB1_9
.LBB1_2:
	add.n	a9, a3, a8
	add.n	a12, a9, a11
	l8ui	a12, a12, 0
	beqi	a12, 2, .LBB1_1
	add.n	a12, a9, a10
	l32i.n	a12, a12, 0
	bne	a12, a4, .LBB1_1
	l32r	a8, .LCPI1_1
	add.n	a8, a9, a8
	l8ui	a8, a8, 0
	bnei	a8, 2, .LBB1_5
	j	.LBB1_11
.LBB1_5:
	l32r	a8, .LCPI1_5
	add.n	a8, a3, a8
	l32i.n	a10, a8, 0
	bnei	a10, 16, .LBB1_6
	j	.LBB1_10
.LBB1_6:
	l32r	a8, .LCPI1_4
	add.n	a8, a3, a8
	l32i.n	a8, a8, 0
	bnei	a8, -1, .LBB1_7
	j	.LBB1_10
.LBB1_7:
	l32r	a11, .LCPI1_3
	add.n	a9, a9, a11
	l8ui	a11, a9, 0
	l32r	a9, .LCPI1_4
	add.n	a9, a3, a9
	addi.n	a12, a8, 1
	s32i.n	a12, a9, 0
	bltui	a10, 16, .LBB1_8
	j	.LBB1_12
.LBB1_8:
	movi	a9, 576
	mull	a9, a10, a9
	add.n	a10, a3, a9
	l32r	a9, .LCPI1_8
	add.n	a12, a10, a9
	movi.n	a9, 0
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_9
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_10
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_11
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_12
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_13
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_14
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_15
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_16
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_17
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_18
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_19
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_20
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_21
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_22
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_23
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_24
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_25
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_26
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_27
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_28
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_29
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_30
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_31
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_32
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_33
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_34
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_35
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_36
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_37
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_38
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_39
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_40
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_41
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_42
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_43
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_44
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_45
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_46
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_47
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_48
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_49
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_50
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_51
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_52
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_53
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_54
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_55
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_56
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_57
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_58
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_59
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_60
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_61
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_62
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_63
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_64
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_65
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_66
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_67
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_68
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_69
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_70
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_71
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_72
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_73
	add.n	a12, a10, a12
	s32i.n	a9, a12, 0
	l32r	a12, .LCPI1_74
	add.n	a12, a10, a12
	s8i	a9, a12, 0
	l32r	a12, .LCPI1_75
	add.n	a12, a10, a12
	s8i	a11, a12, 0
	l32r	a11, .LCPI1_76
	add.n	a11, a10, a11
	movi.n	a12, 1
	s8i	a12, a11, 0
	l32r	a11, .LCPI1_77
	add.n	a11, a10, a11
	s32i.n	a9, a11, 0
	l32r	a11, .LCPI1_78
	add.n	a11, a10, a11
	s32i.n	a9, a11, 0
	l32r	a11, .LCPI1_79
	add.n	a11, a10, a11
	s32i.n	a9, a11, 0
	l32r	a11, .LCPI1_80
	add.n	a11, a10, a11
	s32i.n	a8, a11, 0
	l32r	a11, .LCPI1_81
	add.n	a11, a10, a11
	s8i	a5, a11, 0
	l32r	a11, .LCPI1_82
	add.n	a11, a10, a11
	movi.n	a13, 3
	s8i	a13, a11, 0
	l32r	a11, .LCPI1_83
	add.n	a11, a10, a11
	s32i.n	a4, a11, 0
	l32r	a11, .LCPI1_84
	add.n	a10, a10, a11
	s32i.n	a12, a10, 0
	l32r	a10, .LCPI1_5
	add.n	a10, a3, a10
	l32i.n	a11, a10, 0
	addi.n	a11, a11, 1
	s32i.n	a11, a10, 0
	s32i.n	a8, a2, 4
	s8i	a9, a2, 0
	retw.n
.LBB1_9:
	movi.n	a8, 5
	s8i	a8, a2, 1
	movi.n	a9, 1
	s8i	a9, a2, 0
	retw.n
.LBB1_10:
	movi.n	a8, 4
	s8i	a8, a2, 1
	movi.n	a9, 1
	s8i	a9, a2, 0
	retw.n
.LBB1_11:
	l32r	a10, .LCPI1_85
	l32r	a8, .LCPI1_86
	callx8	a8
.LBB1_12:
	movi.n	a11, 16
	l32r	a12, .LCPI1_6
	l32r	a8, .LCPI1_7
	callx8	a8
.Lfunc_end1:
	.size	_RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12begin_signalCsiYaEfNL9qCJ_29wanted_animation_starts_check, .Lfunc_end1-_RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12begin_signalCsiYaEfNL9qCJ_29wanted_animation_starts_check

	.literal_position
	.literal .LCPI2_0, 33912
	.literal .LCPI2_1, 33926
	.literal .LCPI2_2, 24576
	.literal .LCPI2_3, 33924
	.literal .LCPI2_4, 19980
	.literal .LCPI2_5, 19976
	.literal .LCPI2_6, 33920
	.literal .LCPI2_7, 65535
	.literal .LCPI2_8, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.70
	.literal .LCPI2_9, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI2_10, 13832
	.literal .LCPI2_11, __gtdf2
	.literal .LCPI2_12, 33925
	.literal .LCPI2_13, _RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12signal_childCsiYaEfNL9qCJ_29wanted_animation_starts_check
	.literal .LCPI2_14, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.69
	.literal .LCPI2_15, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI2_16, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.64
	.literal .LCPI2_17, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.section	.text._RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12begin_signalCsiYaEfNL9qCJ_29wanted_animation_starts_check,"ax",@progbits
	.section	.text._RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12finish_entryCsiYaEfNL9qCJ_29wanted_animation_starts_check,"ax",@progbits
	.p2align	2
	.type	_RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12finish_entryCsiYaEfNL9qCJ_29wanted_animation_starts_check,@function
_RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12finish_entryCsiYaEfNL9qCJ_29wanted_animation_starts_check:
	entry	a1, 48
	movi.n	a8, 0
	l32r	a9, .LCPI2_0
	l32r	a10, .LCPI2_1
	j	.LBB2_2
.LBB2_1:
	addi	a8, a8, 32
	l32r	a11, .LCPI2_2
	bne	a8, a11, .LBB2_2
	j	.LBB2_18
.LBB2_2:
	add.n	a6, a3, a8
	add.n	a11, a6, a10
	l8ui	a11, a11, 0
	beqi	a11, 2, .LBB2_1
	add.n	a11, a6, a9
	l32i.n	a11, a11, 0
	bne	a11, a5, .LBB2_1
	l32r	a8, .LCPI2_1
	add.n	a8, a6, a8
	l8ui	a8, a8, 0
	bnei	a8, 2, .LBB2_5
	j	.LBB2_24
.LBB2_5:
	l32r	a8, .LCPI2_3
	add.n	a8, a6, a8
	l8ui	a8, a8, 0
	movi	a9, 147
	bltu	a8, a9, .LBB2_6
	j	.LBB2_19
.LBB2_6:
	_slli	a8, a8, 5
	add.n	a8, a3, a8
	l32r	a9, .LCPI2_4
	add.n	a9, a8, a9
	l32i.n	a10, a9, 0
	l32r	a9, .LCPI2_5
	add.n	a9, a8, a9
	l32i.n	a8, a9, 0
	and	a8, a8, a10
	bnei	a8, -1, .LBB2_7
	j	.LBB2_19
.LBB2_7:
	l8ui	a8, a9, 16
	l8ui	a14, a9, 17
	movi.n	a9, 0
	l32r	a10, .LCPI2_0
	l32r	a11, .LCPI2_1
	j	.LBB2_9
.LBB2_8:
	addi	a9, a9, 32
	l32r	a12, .LCPI2_2
	bne	a9, a12, .LBB2_9
	j	.LBB2_18
.LBB2_9:
	add.n	a12, a3, a9
	add.n	a13, a12, a11
	l8ui	a13, a13, 0
	beqi	a13, 2, .LBB2_8
	add.n	a13, a12, a10
	l32i.n	a13, a13, 0
	bne	a13, a5, .LBB2_8
	l32r	a9, .LCPI2_1
	add.n	a9, a12, a9
	l8ui	a9, a9, 0
	bnei	a9, 2, .LBB2_12
	j	.LBB2_25
.LBB2_12:
	l32r	a9, .LCPI2_6
	add.n	a9, a12, a9
	l16ui	a10, a9, 0
	l32r	a9, .LCPI2_7
	movi.n	a7, 1
	beq	a10, a9, .LBB2_20
	movi	a9, 127
	bgeu	a9, a10, .LBB2_14
	j	.LBB2_26
.LBB2_14:
	movi.n	a9, 48
	mull	a9, a10, a9
	add.n	a9, a3, a9
	l32r	a10, .LCPI2_10
	add.n	a9, a9, a10
	l32i.n	a10, a9, 0
	and	a10, a10, a7
	beqz	a10, .LBB2_18
	and	a8, a8, a7
	beqz	a8, .LBB2_20
	l32i.n	a8, a9, 28
	l8ui	a10, a9, 44
	_slli	a10, a10, 29
	srai	a10, a10, 31
	and	a11, a10, a8
	l32i.n	a8, a9, 24
	and	a10, a10, a8
	movi.n	a12, 0
	s32i.n	a12, a1, 8
	l32r	a8, .LCPI2_11
	s32i.n	a10, a1, 0
	s32i.n	a11, a1, 4
	mov.n	a13, a12
	s32i.n	a14, a1, 12
	callx8	a8
	l32i.n	a14, a1, 12
	l32i.n	a8, a1, 8
	bge	a8, a10, .LBB2_20
	l32r	a8, .LCPI2_12
	add.n	a8, a6, a8
	l8ui	a9, a8, 0
	movi.n	a10, 64
	or	a9, a9, a10
	s8i	a9, a8, 0
	l32i.n	a8, a1, 4
	s32i.n	a8, a2, 12
	l32i.n	a8, a1, 0
	s32i.n	a8, a2, 8
	s32i.n	a5, a2, 4
	movi.n	a8, 6
	s8i	a8, a2, 0
	retw.n
.LBB2_18:
	movi	a8, 1534
	s16i	a8, a2, 0
	retw.n
.LBB2_19:
	movi	a8, 1022
	s16i	a8, a2, 0
	retw.n
.LBB2_20:
	and	a8, a14, a7
	movi	a7, 255
	bnez	a8, .LBB2_23
	l32r	a8, .LCPI2_13
	mov.n	a10, a3
	mov.n	a11, a4
	mov.n	a12, a5
	callx8	a8
	and	a8, a10, a7
	beq	a8, a7, .LBB2_23
	movi	a8, 254
	s8i	a8, a2, 0
	s8i	a10, a2, 1
	retw.n
.LBB2_23:
	s8i	a7, a2, 0
	retw.n
.LBB2_24:
	l32r	a10, .LCPI2_16
	l32r	a8, .LCPI2_17
	callx8	a8
.LBB2_25:
	l32r	a10, .LCPI2_14
	l32r	a8, .LCPI2_15
	callx8	a8
.LBB2_26:
	movi	a11, 128
	l32r	a12, .LCPI2_8
	l32r	a8, .LCPI2_9
	callx8	a8
.Lfunc_end2:
	.size	_RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12finish_entryCsiYaEfNL9qCJ_29wanted_animation_starts_check, .Lfunc_end2-_RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12finish_entryCsiYaEfNL9qCJ_29wanted_animation_starts_check

	.literal_position
	.literal .LCPI3_0, 58480
	.literal .LCPI3_1, 58472
	.literal .LCPI3_2, 33912
	.literal .LCPI3_3, 33926
	.literal .LCPI3_4, 24576
	.literal .LCPI3_5, 33924
	.literal .LCPI3_6, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.66
	.literal .LCPI3_7, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI3_8, 25196
	.literal .LCPI3_9, 25192
	.literal .LCPI3_10, 25180
	.literal .LCPI3_11, 25176
	.literal .LCPI3_12, 25164
	.literal .LCPI3_13, 25160
	.literal .LCPI3_14, 25148
	.literal .LCPI3_15, 25144
	.literal .LCPI3_16, 25132
	.literal .LCPI3_17, 25128
	.literal .LCPI3_18, 25116
	.literal .LCPI3_19, 25112
	.literal .LCPI3_20, 25100
	.literal .LCPI3_21, 25096
	.literal .LCPI3_22, 25084
	.literal .LCPI3_23, 25080
	.literal .LCPI3_24, 25068
	.literal .LCPI3_25, 25064
	.literal .LCPI3_26, 25052
	.literal .LCPI3_27, 25048
	.literal .LCPI3_28, 25036
	.literal .LCPI3_29, 25032
	.literal .LCPI3_30, 25020
	.literal .LCPI3_31, 25016
	.literal .LCPI3_32, 25004
	.literal .LCPI3_33, 25000
	.literal .LCPI3_34, 24988
	.literal .LCPI3_35, 24984
	.literal .LCPI3_36, 24972
	.literal .LCPI3_37, 24968
	.literal .LCPI3_38, 24956
	.literal .LCPI3_39, 24952
	.literal .LCPI3_40, 24940
	.literal .LCPI3_41, 24936
	.literal .LCPI3_42, 24924
	.literal .LCPI3_43, 24920
	.literal .LCPI3_44, 24908
	.literal .LCPI3_45, 24904
	.literal .LCPI3_46, 24892
	.literal .LCPI3_47, 24888
	.literal .LCPI3_48, 24876
	.literal .LCPI3_49, 24872
	.literal .LCPI3_50, 24860
	.literal .LCPI3_51, 24856
	.literal .LCPI3_52, 24844
	.literal .LCPI3_53, 24840
	.literal .LCPI3_54, 24828
	.literal .LCPI3_55, 24824
	.literal .LCPI3_56, 24812
	.literal .LCPI3_57, 24808
	.literal .LCPI3_58, 24796
	.literal .LCPI3_59, 24792
	.literal .LCPI3_60, 24780
	.literal .LCPI3_61, 24776
	.literal .LCPI3_62, 24764
	.literal .LCPI3_63, 24760
	.literal .LCPI3_64, 24748
	.literal .LCPI3_65, 24744
	.literal .LCPI3_66, 24732
	.literal .LCPI3_67, 24728
	.literal .LCPI3_68, 24716
	.literal .LCPI3_69, 24712
	.literal .LCPI3_70, 24700
	.literal .LCPI3_71, 24696
	.literal .LCPI3_72, 24684
	.literal .LCPI3_73, 24680
	.literal .LCPI3_74, 25232
	.literal .LCPI3_75, 25216
	.literal .LCPI3_76, 25212
	.literal .LCPI3_77, 25208
	.literal .LCPI3_78, 25248
	.literal .LCPI3_79, 25244
	.literal .LCPI3_80, 25240
	.literal .LCPI3_81, 25236
	.literal .LCPI3_82, 25249
	.literal .LCPI3_83, 25250
	.literal .LCPI3_84, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.65
	.literal .LCPI3_85, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.section	.text._RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12finish_entryCsiYaEfNL9qCJ_29wanted_animation_starts_check,"ax",@progbits
	.section	.text._RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12signal_childCsiYaEfNL9qCJ_29wanted_animation_starts_check,"ax",@progbits
	.p2align	2
	.type	_RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12signal_childCsiYaEfNL9qCJ_29wanted_animation_starts_check,@function
_RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12signal_childCsiYaEfNL9qCJ_29wanted_animation_starts_check:
	entry	a1, 32
	l32r	a8, .LCPI3_1
	add.n	a8, a2, a8
	l32i.n	a10, a8, 0
	movi.n	a8, 4
	bnei	a10, 16, .LBB3_1
	j	.LBB3_9
.LBB3_1:
	l32r	a9, .LCPI3_0
	add.n	a9, a2, a9
	l32i.n	a9, a9, 0
	bnei	a9, -1, .LBB3_2
	j	.LBB3_9
.LBB3_2:
	movi.n	a9, 0
	l32r	a12, .LCPI3_2
	l32r	a13, .LCPI3_3
	movi.n	a8, 5
	j	.LBB3_4
.LBB3_3:
	addi	a9, a9, 32
	l32r	a11, .LCPI3_4
	bne	a9, a11, .LBB3_4
	j	.LBB3_9
.LBB3_4:
	add.n	a11, a2, a9
	add.n	a14, a11, a13
	l8ui	a14, a14, 0
	beqi	a14, 2, .LBB3_3
	add.n	a14, a11, a12
	l32i.n	a14, a14, 0
	bne	a14, a4, .LBB3_3
	l32r	a8, .LCPI3_3
	add.n	a8, a11, a8
	l8ui	a8, a8, 0
	bnei	a8, 2, .LBB3_7
	j	.LBB3_10
.LBB3_7:
	bltui	a10, 16, .LBB3_8
	j	.LBB3_11
.LBB3_8:
	l32r	a8, .LCPI3_5
	add.n	a8, a11, a8
	l8ui	a8, a8, 0
	movi	a9, 576
	mull	a9, a10, a9
	add.n	a9, a2, a9
	l32r	a10, .LCPI3_8
	add.n	a11, a9, a10
	movi.n	a10, 0
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_9
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_10
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_11
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_12
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_13
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_14
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_15
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_16
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_17
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_18
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_19
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_20
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_21
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_22
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_23
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_24
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_25
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_26
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_27
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_28
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_29
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_30
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_31
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_32
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_33
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_34
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_35
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_36
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_37
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_38
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_39
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_40
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_41
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_42
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_43
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_44
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_45
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_46
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_47
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_48
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_49
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_50
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_51
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_52
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_53
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_54
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_55
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_56
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_57
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_58
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_59
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_60
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_61
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_62
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_63
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_64
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_65
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_66
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_67
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_68
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_69
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_70
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_71
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_72
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_73
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_74
	add.n	a11, a9, a11
	s32i.n	a3, a11, 0
	l32r	a11, .LCPI3_75
	add.n	a11, a9, a11
	movi	a12, 515
	s16i	a12, a11, 0
	l32r	a11, .LCPI3_76
	add.n	a11, a9, a11
	s32i.n	a4, a11, 0
	l32r	a11, .LCPI3_77
	add.n	a11, a9, a11
	movi.n	a12, 1
	s32i.n	a12, a11, 0
	l32r	a11, .LCPI3_78
	add.n	a11, a9, a11
	s8i	a10, a11, 0
	l32r	a11, .LCPI3_79
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_80
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_81
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI3_82
	add.n	a11, a9, a11
	s8i	a8, a11, 0
	l32r	a8, .LCPI3_83
	add.n	a8, a9, a8
	s8i	a10, a8, 0
	l32r	a8, .LCPI3_1
	add.n	a8, a2, a8
	l32i.n	a9, a8, 0
	addi.n	a9, a9, 1
	s32i.n	a9, a8, 0
	movi	a8, 255
.LBB3_9:
	mov.n	a2, a8
	retw.n
.LBB3_10:
	l32r	a10, .LCPI3_84
	l32r	a8, .LCPI3_85
	callx8	a8
.LBB3_11:
	movi.n	a11, 16
	l32r	a12, .LCPI3_6
	l32r	a8, .LCPI3_7
	callx8	a8
.Lfunc_end3:
	.size	_RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12signal_childCsiYaEfNL9qCJ_29wanted_animation_starts_check, .Lfunc_end3-_RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12signal_childCsiYaEfNL9qCJ_29wanted_animation_starts_check

	.literal_position
	.literal .LCPI4_0, 13824
	.section	.text._RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12signal_childCsiYaEfNL9qCJ_29wanted_animation_starts_check,"ax",@progbits
	.section	.text._RNvMs1_NtCsjJ35ykBksse_12wanted_round7win_keyINtB5_4KeysKj40_Kjc0_E7releaseCsiYaEfNL9qCJ_29wanted_animation_starts_check,"ax",@progbits
	.p2align	2
	.type	_RNvMs1_NtCsjJ35ykBksse_12wanted_round7win_keyINtB5_4KeysKj40_Kjc0_E7releaseCsiYaEfNL9qCJ_29wanted_animation_starts_check,@function
_RNvMs1_NtCsjJ35ykBksse_12wanted_round7win_keyINtB5_4KeysKj40_Kjc0_E7releaseCsiYaEfNL9qCJ_29wanted_animation_starts_check:
	entry	a1, 32
	mov.n	a8, a2
	movi.n	a11, 0
	movi.n	a10, 1
	movi	a12, 216
	movi.n	a2, 2
	j	.LBB4_2
.LBB4_1:
	add.n	a11, a11, a12
	l32r	a9, .LCPI4_0
	beq	a11, a9, .LBB4_9
.LBB4_2:
	add.n	a9, a8, a11
	l32i.n	a13, a9, 0
	and	a13, a13, a10
	beqz	a13, .LBB4_1
	l32i.n	a13, a9, 12
	l32i.n	a14, a9, 8
	xor	a14, a14, a4
	xor	a13, a13, a5
	or	a13, a14, a13
	bnez	a13, .LBB4_1
	l32i.n	a8, a9, 0
	and	a8, a8, a10
	beqz	a8, .LBB4_9
	l32i	a8, a9, 212
	bnei	a8, 1, .LBB4_7
	movi.n	a8, 0
	s32i.n	a8, a9, 4
	s32i.n	a8, a9, 0
	j	.LBB4_8
.LBB4_7:
	addi.n	a8, a8, -1
	s32i	a8, a9, 212
.LBB4_8:
	movi	a2, 255
.LBB4_9:
	retw.n
.Lfunc_end4:
	.size	_RNvMs1_NtCsjJ35ykBksse_12wanted_round7win_keyINtB5_4KeysKj40_Kjc0_E7releaseCsiYaEfNL9qCJ_29wanted_animation_starts_check, .Lfunc_end4-_RNvMs1_NtCsjJ35ykBksse_12wanted_round7win_keyINtB5_4KeysKj40_Kjc0_E7releaseCsiYaEfNL9qCJ_29wanted_animation_starts_check

	.literal_position
	.literal .LCPI5_0, 65535
	.literal .LCPI5_1, 7040
	.literal .LCPI5_2, 6404
	.literal .LCPI5_3, 6408
	.literal .LCPI5_4, 6412
	.literal .LCPI5_5, 6416
	.literal .LCPI5_6, 6420
	.literal .LCPI5_7, 6424
	.literal .LCPI5_8, 6428
	.literal .LCPI5_9, 6432
	.literal .LCPI5_10, 6436
	.literal .LCPI5_11, 6440
	.literal .LCPI5_12, 6444
	.literal .LCPI5_13, 6448
	.literal .LCPI5_14, 6452
	.literal .LCPI5_15, 6456
	.literal .LCPI5_16, 6460
	.literal .LCPI5_17, 6464
	.literal .LCPI5_18, 6468
	.literal .LCPI5_19, 6472
	.literal .LCPI5_20, 6476
	.literal .LCPI5_21, 6480
	.literal .LCPI5_22, 6484
	.literal .LCPI5_23, 6488
	.literal .LCPI5_24, 6492
	.literal .LCPI5_25, 6496
	.literal .LCPI5_26, 6500
	.literal .LCPI5_27, 6504
	.literal .LCPI5_28, 6508
	.literal .LCPI5_29, 6512
	.literal .LCPI5_30, 6516
	.literal .LCPI5_31, 6520
	.literal .LCPI5_32, 6524
	.section	.text._RNvMs1_NtCsjJ35ykBksse_12wanted_round7win_keyINtB5_4KeysKj40_Kjc0_E7releaseCsiYaEfNL9qCJ_29wanted_animation_starts_check,"ax",@progbits
	.section	.text._RNvMs_NtCsjJ35ykBksse_12wanted_round18presentation_marksINtB4_5MarksKj300_E4pushCsiYaEfNL9qCJ_29wanted_animation_starts_check,"ax",@progbits
	.p2align	2
	.type	_RNvMs_NtCsjJ35ykBksse_12wanted_round18presentation_marksINtB4_5MarksKj300_E4pushCsiYaEfNL9qCJ_29wanted_animation_starts_check,@function
_RNvMs_NtCsjJ35ykBksse_12wanted_round18presentation_marksINtB4_5MarksKj300_E4pushCsiYaEfNL9qCJ_29wanted_animation_starts_check:
	entry	a1, 32
	mov.n	a8, a2
	l32r	a9, .LCPI5_0
	and	a9, a3, a9
	movi.n	a2, 0
	beqz	a9, .LBB5_5
	l32r	a9, .LCPI5_0
	and	a9, a3, a9
	addi.n	a9, a9, -1
	movi	a10, 767
	bgeu	a10, a9, .LBB5_2
	j	.LBB5_5
.LBB5_2:
	l32r	a10, .LCPI5_1
	add.n	a10, a8, a10
	l32i.n	a10, a10, 0
	beqz	a10, .LBB5_6
	movi	a2, 255
	and	a10, a4, a2
	_slli	a10, a10, 7
	add.n	a12, a8, a10
	addmi	a10, a12, 6400
	l32i.n	a11, a10, 0
	l32r	a13, .LCPI5_2
	add.n	a13, a12, a13
	l32i.n	a13, a13, 0
	add.n	a13, a13, a11
	l32r	a14, .LCPI5_3
	add.n	a14, a12, a14
	l32i.n	a14, a14, 0
	add.n	a13, a13, a14
	l32r	a14, .LCPI5_4
	add.n	a14, a12, a14
	l32i.n	a14, a14, 0
	add.n	a13, a13, a14
	l32r	a14, .LCPI5_5
	add.n	a14, a12, a14
	l32i.n	a14, a14, 0
	add.n	a13, a13, a14
	l32r	a14, .LCPI5_6
	add.n	a14, a12, a14
	l32i.n	a14, a14, 0
	add.n	a13, a13, a14
	l32r	a14, .LCPI5_7
	add.n	a14, a12, a14
	l32i.n	a14, a14, 0
	add.n	a13, a13, a14
	l32r	a14, .LCPI5_8
	add.n	a14, a12, a14
	l32i.n	a14, a14, 0
	add.n	a13, a13, a14
	l32r	a14, .LCPI5_9
	add.n	a14, a12, a14
	l32i.n	a14, a14, 0
	add.n	a13, a13, a14
	l32r	a14, .LCPI5_10
	add.n	a14, a12, a14
	l32i.n	a14, a14, 0
	add.n	a13, a13, a14
	l32r	a14, .LCPI5_11
	add.n	a14, a12, a14
	l32i.n	a14, a14, 0
	add.n	a13, a13, a14
	l32r	a14, .LCPI5_12
	add.n	a14, a12, a14
	l32i.n	a14, a14, 0
	add.n	a13, a13, a14
	l32r	a14, .LCPI5_13
	add.n	a14, a12, a14
	l32i.n	a14, a14, 0
	add.n	a13, a13, a14
	l32r	a14, .LCPI5_14
	add.n	a14, a12, a14
	l32i.n	a14, a14, 0
	add.n	a13, a13, a14
	l32r	a14, .LCPI5_15
	add.n	a14, a12, a14
	l32i.n	a14, a14, 0
	add.n	a13, a13, a14
	l32r	a14, .LCPI5_16
	add.n	a14, a12, a14
	l32i.n	a14, a14, 0
	add.n	a13, a13, a14
	l32r	a14, .LCPI5_17
	add.n	a14, a12, a14
	l32i.n	a14, a14, 0
	add.n	a13, a13, a14
	l32r	a14, .LCPI5_18
	add.n	a14, a12, a14
	l32i.n	a14, a14, 0
	add.n	a13, a13, a14
	l32r	a14, .LCPI5_19
	add.n	a14, a12, a14
	l32i.n	a14, a14, 0
	add.n	a13, a13, a14
	l32r	a14, .LCPI5_20
	add.n	a14, a12, a14
	l32i.n	a14, a14, 0
	add.n	a13, a13, a14
	l32r	a14, .LCPI5_21
	add.n	a14, a12, a14
	l32i.n	a14, a14, 0
	add.n	a13, a13, a14
	l32r	a14, .LCPI5_22
	add.n	a14, a12, a14
	l32i.n	a14, a14, 0
	add.n	a13, a13, a14
	l32r	a14, .LCPI5_23
	add.n	a14, a12, a14
	l32i.n	a14, a14, 0
	add.n	a13, a13, a14
	l32r	a14, .LCPI5_24
	add.n	a14, a12, a14
	l32i.n	a14, a14, 0
	add.n	a13, a13, a14
	l32r	a14, .LCPI5_25
	add.n	a14, a12, a14
	l32i.n	a14, a14, 0
	add.n	a13, a13, a14
	l32r	a14, .LCPI5_26
	add.n	a14, a12, a14
	l32i.n	a14, a14, 0
	add.n	a13, a13, a14
	l32r	a14, .LCPI5_27
	add.n	a14, a12, a14
	l32i.n	a14, a14, 0
	add.n	a13, a13, a14
	l32r	a14, .LCPI5_28
	add.n	a14, a12, a14
	l32i.n	a14, a14, 0
	add.n	a13, a13, a14
	l32r	a14, .LCPI5_29
	add.n	a14, a12, a14
	l32i.n	a14, a14, 0
	add.n	a13, a13, a14
	l32r	a14, .LCPI5_30
	add.n	a14, a12, a14
	l32i.n	a14, a14, 0
	add.n	a13, a13, a14
	l32r	a14, .LCPI5_31
	add.n	a14, a12, a14
	l32i.n	a14, a14, 0
	add.n	a13, a13, a14
	l32r	a14, .LCPI5_32
	add.n	a12, a12, a14
	l32i.n	a12, a12, 0
	add.n	a12, a13, a12
	beqi	a12, -1, .LBB5_7
	addi.n	a11, a11, 1
	s32i.n	a11, a10, 0
	addx8	a8, a9, a8
	l32i	a9, a8, 256
	movi.n	a10, 1
	or	a9, a9, a10
	s32i	a9, a8, 256
.LBB5_5:
	retw.n
.LBB5_6:
	movi.n	a2, 1
	retw.n
.LBB5_7:
	movi.n	a2, 3
	retw.n
.Lfunc_end5:
	.size	_RNvMs_NtCsjJ35ykBksse_12wanted_round18presentation_marksINtB4_5MarksKj300_E4pushCsiYaEfNL9qCJ_29wanted_animation_starts_check, .Lfunc_end5-_RNvMs_NtCsjJ35ykBksse_12wanted_round18presentation_marksINtB4_5MarksKj300_E4pushCsiYaEfNL9qCJ_29wanted_animation_starts_check

	.literal_position
	.literal .LCPI6_0, 2147483647
	.literal .LCPI6_1, 1048575
	.literal .LCPI6_2, 2146435072
	.literal .LCPI6_3, -1048576
	.literal .LCPI6_4, 2145386496
	.literal .LCPI6_5, 33912
	.literal .LCPI6_6, 33926
	.literal .LCPI6_7, 24576
	.literal .LCPI6_8, 33920
	.literal .LCPI6_9, 65535
	.literal .LCPI6_10, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.60
	.literal .LCPI6_11, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI6_12, __nedf2
	.literal .LCPI6_13, 13832
	.literal .LCPI6_14, 6144
	.literal .LCPI6_15, 13872
	.literal .LCPI6_16, 13868
	.literal .LCPI6_17, 13864
	.literal .LCPI6_18, 13860
	.literal .LCPI6_19, 13856
	.literal .LCPI6_20, 13852
	.literal .LCPI6_21, 13848
	.literal .LCPI6_22, 13844
	.literal .LCPI6_23, 13840
	.literal .LCPI6_24, 13836
	.literal .LCPI6_25, 13876
	.literal .LCPI6_26, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.61
	.literal .LCPI6_27, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI6_28, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.59
	.literal .LCPI6_29, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.section	.text._RNvMs_NtCsjJ35ykBksse_12wanted_round18presentation_marksINtB4_5MarksKj300_E4pushCsiYaEfNL9qCJ_29wanted_animation_starts_check,"ax",@progbits
	.section	.text._RNvXs1_NtCsjJ35ykBksse_12wanted_round22animation_presentationINtNtB7_22presentation_instances9InstancesKj300_Kj40_Kj80_Kj10_ENtB5_13InstanceStore11set_metricsCsiYaEfNL9qCJ_29wanted_animation_starts_check,"ax",@progbits
	.p2align	2
	.type	_RNvXs1_NtCsjJ35ykBksse_12wanted_round22animation_presentationINtNtB7_22presentation_instances9InstancesKj300_Kj40_Kj80_Kj10_ENtB5_13InstanceStore11set_metricsCsiYaEfNL9qCJ_29wanted_animation_starts_check,@function
_RNvXs1_NtCsjJ35ykBksse_12wanted_round22animation_presentationINtNtB7_22presentation_instances9InstancesKj300_Kj40_Kj80_Kj10_ENtB5_13InstanceStore11set_metricsCsiYaEfNL9qCJ_29wanted_animation_starts_check:
	entry	a1, 48
	l32i.n	a7, a4, 48
	movi.n	a8, 1
	movi.n	a9, 0
	mov.n	a11, a8
	beq	a7, a9, .LBB6_2
	mov.n	a11, a9
.LBB6_2:
	l32i.n	a6, a4, 52
	l32r	a10, .LCPI6_0
	and	a10, a6, a10
	sub	a12, a10, a11
	l32r	a14, .LCPI6_1
	mov.n	a15, a8
	bgeu	a12, a14, .LBB6_15
	mov.n	a11, a8
	beq	a7, a9, .LBB6_16
.LBB6_4:
	mov.n	a13, a11
	bne	a12, a14, .LBB6_17
.LBB6_5:
	mov.n	a12, a8
	blt	a6, a9, .LBB6_7
.LBB6_6:
	mov.n	a12, a9
.LBB6_7:
	l32r	a14, .LCPI6_2
	xor	a15, a10, a14
	or	a5, a7, a15
	mov.n	a15, a8
	bne	a5, a9, .LBB6_18
	and	a5, a13, a12
	mov.n	a13, a8
	bge	a14, a10, .LBB6_19
.LBB6_9:
	or	a15, a5, a15
	beq	a10, a14, .LBB6_11
.LBB6_10:
	mov.n	a11, a13
.LBB6_11:
	or	a11, a15, a11
	l32r	a13, .LCPI6_3
	add.n	a10, a10, a13
	l32r	a13, .LCPI6_4
	bltu	a10, a13, .LBB6_13
	mov.n	a8, a9
.LBB6_13:
	and	a8, a8, a12
	or	a8, a11, a8
	beqz	a8, .LBB6_20
	movi.n	a8, 3
	mov.n	a2, a8
	retw.n
.LBB6_15:
	mov.n	a15, a9
	mov.n	a11, a8
	bne	a7, a9, .LBB6_4
.LBB6_16:
	mov.n	a11, a9
	mov.n	a13, a11
	beq	a12, a14, .LBB6_5
.LBB6_17:
	mov.n	a13, a15
	mov.n	a12, a8
	bge	a6, a9, .LBB6_6
	j	.LBB6_7
.LBB6_18:
	mov.n	a15, a9
	and	a5, a13, a12
	mov.n	a13, a8
	blt	a14, a10, .LBB6_9
.LBB6_19:
	mov.n	a13, a9
	or	a15, a5, a15
	bne	a10, a14, .LBB6_10
	j	.LBB6_11
.LBB6_20:
	l32r	a10, .LCPI6_5
	l32r	a11, .LCPI6_6
	movi.n	a8, 5
	j	.LBB6_22
.LBB6_21:
	addi	a9, a9, 32
	l32r	a12, .LCPI6_7
	bne	a9, a12, .LBB6_22
	j	.LBB6_43
.LBB6_22:
	add.n	a5, a2, a9
	add.n	a12, a5, a11
	l8ui	a12, a12, 0
	beqi	a12, 2, .LBB6_21
	add.n	a12, a5, a10
	l32i.n	a12, a12, 0
	bne	a12, a3, .LBB6_21
	l32r	a8, .LCPI6_6
	add.n	a8, a5, a8
	l8ui	a8, a8, 0
	bnei	a8, 2, .LBB6_25
	j	.LBB6_50
.LBB6_25:
	l32r	a8, .LCPI6_8
	add.n	a8, a5, a8
	l16ui	a10, a8, 0
	l32r	a8, .LCPI6_9
	bne	a10, a8, .LBB6_26
	j	.LBB6_44
.LBB6_26:
	movi	a8, 127
	bgeu	a8, a10, .LBB6_27
	j	.LBB6_52
.LBB6_27:
	l32i.n	a8, a4, 16
	s32i.n	a8, a1, 0
	l32i.n	a8, a4, 0
	s32i.n	a8, a1, 4
.LBB6_28:
	movi.n	a8, 48
	mull	a8, a10, a8
	add.n	a8, a2, a8
	l32r	a9, .LCPI6_15
	add.n	a12, a8, a9
	l32i.n	a11, a4, 8
	l32i.n	a15, a4, 24
	l32i.n	a2, a4, 40
	l32i.n	a9, a4, 32
	s32i.n	a3, a12, 0
	l32r	a12, .LCPI6_16
	add.n	a12, a8, a12
	l32i.n	a14, a4, 12
	l32i.n	a3, a4, 28
	l32i.n	a4, a4, 44
	s32i.n	a6, a12, 0
	l32r	a12, .LCPI6_17
	add.n	a12, a8, a12
	s32i.n	a7, a12, 0
	movi.n	a12, 1
	and	a7, a9, a12
	movi.n	a13, 0
	bne	a7, a13, .LBB6_30
	mov.n	a4, a13
.LBB6_30:
	l32r	a6, .LCPI6_18
	add.n	a6, a8, a6
	s32i.n	a4, a6, 0
	bne	a7, a13, .LBB6_32
	mov.n	a2, a13
.LBB6_32:
	l32r	a7, .LCPI6_19
	add.n	a7, a8, a7
	s32i.n	a2, a7, 0
	l32i.n	a4, a1, 0
	and	a7, a4, a12
	bne	a7, a13, .LBB6_34
	mov.n	a3, a13
.LBB6_34:
	l32r	a6, .LCPI6_20
	add.n	a6, a8, a6
	s32i.n	a3, a6, 0
	bne	a7, a13, .LBB6_36
	mov.n	a15, a13
.LBB6_36:
	l32r	a7, .LCPI6_21
	add.n	a7, a8, a7
	s32i.n	a15, a7, 0
	l32i.n	a6, a1, 4
	and	a15, a6, a12
	bne	a15, a13, .LBB6_38
	mov.n	a14, a13
.LBB6_38:
	l32r	a7, .LCPI6_22
	add.n	a7, a8, a7
	s32i.n	a14, a7, 0
	bne	a15, a13, .LBB6_40
	mov.n	a11, a13
.LBB6_40:
	l32r	a14, .LCPI6_23
	add.n	a14, a8, a14
	s32i.n	a11, a14, 0
	l32r	a11, .LCPI6_24
	add.n	a11, a8, a11
	s32i.n	a13, a11, 0
	l32r	a11, .LCPI6_13
	add.n	a11, a8, a11
	s32i.n	a12, a11, 0
	l32r	a11, .LCPI6_25
	add.n	a8, a8, a11
	_slli	a11, a4, 1
	or	a11, a11, a6
	_slli	a9, a9, 2
	or	a9, a11, a9
	s8i	a9, a8, 0
	l32r	a8, .LCPI6_6
	add.n	a8, a5, a8
	l8ui	a8, a8, 0
	beqi	a8, 2, .LBB6_51
	l32r	a8, .LCPI6_8
	add.n	a8, a5, a8
	s16i	a10, a8, 0
.LBB6_42:
	movi	a8, 255
.LBB6_43:
	mov.n	a2, a8
	retw.n
.LBB6_44:
	l32i.n	a8, a4, 4
	l32i.n	a9, a4, 20
	or	a8, a8, a9
	l32i.n	a9, a4, 0
	l32i.n	a10, a4, 16
	s32i.n	a9, a1, 4
	s32i.n	a10, a1, 0
	or	a9, a9, a10
	or	a8, a9, a8
	bnez	a8, .LBB6_47
	movi.n	a12, 0
	l32r	a8, .LCPI6_12
	mov.n	a10, a7
	mov.n	a11, a6
	mov.n	a13, a12
	callx8	a8
	bnez	a10, .LBB6_47
	l32i.n	a8, a4, 36
	l32i.n	a9, a4, 32
	or	a8, a9, a8
	beqz	a8, .LBB6_42
.LBB6_47:
	l32r	a8, .LCPI6_13
	add.n	a9, a2, a8
	movi.n	a11, 0
	movi.n	a8, 4
	mov.n	a10, a11
.LBB6_48:
	add.n	a12, a9, a11
	l32i.n	a13, a12, 4
	l32i.n	a12, a12, 0
	or	a12, a12, a13
	beqz	a12, .LBB6_28
	addi	a11, a11, 48
	addi.n	a10, a10, 1
	l32r	a12, .LCPI6_14
	bne	a11, a12, .LBB6_48
	j	.LBB6_43
.LBB6_50:
	l32r	a10, .LCPI6_28
	l32r	a8, .LCPI6_29
	callx8	a8
.LBB6_51:
	l32r	a10, .LCPI6_26
	l32r	a8, .LCPI6_27
	callx8	a8
.LBB6_52:
	movi	a11, 128
	l32r	a12, .LCPI6_10
	l32r	a8, .LCPI6_11
	callx8	a8
.Lfunc_end6:
	.size	_RNvXs1_NtCsjJ35ykBksse_12wanted_round22animation_presentationINtNtB7_22presentation_instances9InstancesKj300_Kj40_Kj80_Kj10_ENtB5_13InstanceStore11set_metricsCsiYaEfNL9qCJ_29wanted_animation_starts_check, .Lfunc_end6-_RNvXs1_NtCsjJ35ykBksse_12wanted_round22animation_presentationINtNtB7_22presentation_instances9InstancesKj300_Kj40_Kj80_Kj10_ENtB5_13InstanceStore11set_metricsCsiYaEfNL9qCJ_29wanted_animation_starts_check

	.literal_position
	.literal .LCPI7_0, 33912
	.literal .LCPI7_1, 33926
	.literal .LCPI7_2, 24576
	.literal .LCPI7_3, 33908
	.literal .LCPI7_4, 33904
	.literal .LCPI7_5, 33900
	.literal .LCPI7_6, 33896
	.literal .LCPI7_7, 33927
	.literal .LCPI7_8, 33925
	.literal .LCPI7_9, 33924
	.literal .LCPI7_10, 33922
	.literal .LCPI7_11, 33916
	.literal .LCPI7_12, 19980
	.literal .LCPI7_13, 19976
	.literal .LCPI7_14, 33920
	.literal .LCPI7_15, 65535
	.literal .LCPI7_16, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.70
	.literal .LCPI7_17, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI7_18, 13832
	.literal .LCPI7_19, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.69
	.literal .LCPI7_20, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI7_21, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.67
	.literal .LCPI7_22, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.section	.text._RNvXs1_NtCsjJ35ykBksse_12wanted_round22animation_presentationINtNtB7_22presentation_instances9InstancesKj300_Kj40_Kj80_Kj10_ENtB5_13InstanceStore11set_metricsCsiYaEfNL9qCJ_29wanted_animation_starts_check,"ax",@progbits
	.section	.text._RNvXs1_NtCsjJ35ykBksse_12wanted_round22animation_presentationINtNtB7_22presentation_instances9InstancesKj300_Kj40_Kj80_Kj10_ENtB5_13InstanceStore4viewCsiYaEfNL9qCJ_29wanted_animation_starts_check,"ax",@progbits
	.p2align	2
	.type	_RNvXs1_NtCsjJ35ykBksse_12wanted_round22animation_presentationINtNtB7_22presentation_instances9InstancesKj300_Kj40_Kj80_Kj10_ENtB5_13InstanceStore4viewCsiYaEfNL9qCJ_29wanted_animation_starts_check,@function
_RNvXs1_NtCsjJ35ykBksse_12wanted_round22animation_presentationINtNtB7_22presentation_instances9InstancesKj300_Kj40_Kj80_Kj10_ENtB5_13InstanceStore4viewCsiYaEfNL9qCJ_29wanted_animation_starts_check:
	entry	a1, 80
	movi.n	a8, 0
	l32r	a9, .LCPI7_0
	l32r	a11, .LCPI7_1
	j	.LBB7_2
.LBB7_1:
	addi	a8, a8, 32
	l32r	a10, .LCPI7_2
	bne	a8, a10, .LBB7_2
	j	.LBB7_21
.LBB7_2:
	add.n	a10, a3, a8
	add.n	a12, a10, a11
	l8ui	a12, a12, 0
	beqi	a12, 2, .LBB7_1
	add.n	a12, a10, a9
	l32i.n	a12, a12, 0
	bne	a12, a4, .LBB7_1
	l32r	a8, .LCPI7_1
	add.n	a8, a10, a8
	l8ui	a9, a8, 0
	bnei	a9, 2, .LBB7_5
	j	.LBB7_24
.LBB7_5:
	l32r	a8, .LCPI7_3
	add.n	a8, a10, a8
	l32i.n	a8, a8, 0
	s32i.n	a8, a1, 44
	l32r	a8, .LCPI7_4
	add.n	a8, a10, a8
	l32i.n	a8, a8, 0
	s32i.n	a8, a1, 32
	l32r	a8, .LCPI7_5
	add.n	a8, a10, a8
	l32i.n	a8, a8, 0
	s32i.n	a8, a1, 40
	l32r	a8, .LCPI7_6
	add.n	a8, a10, a8
	l32i.n	a15, a8, 0
	l32r	a8, .LCPI7_7
	add.n	a8, a10, a8
	l8ui	a8, a8, 0
	s32i.n	a8, a1, 36
	l32r	a8, .LCPI7_8
	add.n	a8, a10, a8
	l8ui	a8, a8, 0
	l32r	a11, .LCPI7_9
	add.n	a11, a10, a11
	l8ui	a7, a11, 0
	l32r	a11, .LCPI7_10
	add.n	a11, a10, a11
	l16ui	a6, a11, 0
	l32r	a11, .LCPI7_11
	add.n	a10, a10, a11
	l32i.n	a11, a10, 0
	movi.n	a10, 0
	mov.n	a5, a10
	beqz	a11, .LBB7_12
	movi	a12, 147
	bgeu	a7, a12, .LBB7_10
	_slli	a12, a7, 5
	add.n	a12, a3, a12
	l32r	a13, .LCPI7_12
	add.n	a13, a12, a13
	l32i.n	a13, a13, 0
	l32r	a14, .LCPI7_13
	add.n	a12, a12, a14
	l32i.n	a14, a12, 0
	and	a13, a14, a13
	beqi	a13, -1, .LBB7_10
	l32i.n	a12, a12, 24
	beq	a11, a12, .LBB7_11
	movi.n	a5, 0
	j	.LBB7_12
.LBB7_10:
	movi.n	a8, -1
	s32i.n	a8, a2, 4
	s32i.n	a8, a2, 0
	movi.n	a8, 3
	s8i	a8, a2, 8
	retw.n
.LBB7_11:
	movi.n	a5, 1
.LBB7_12:
	l32r	a11, .LCPI7_0
	l32r	a12, .LCPI7_1
	j	.LBB7_14
.LBB7_13:
	addi	a10, a10, 32
	l32r	a13, .LCPI7_2
	bne	a10, a13, .LBB7_14
	j	.LBB7_21
.LBB7_14:
	add.n	a13, a3, a10
	add.n	a14, a13, a12
	l8ui	a14, a14, 0
	beqi	a14, 2, .LBB7_13
	add.n	a14, a13, a11
	l32i.n	a14, a14, 0
	bne	a14, a4, .LBB7_13
	l32r	a10, .LCPI7_1
	add.n	a10, a13, a10
	l8ui	a10, a10, 0
	bnei	a10, 2, .LBB7_17
	j	.LBB7_25
.LBB7_17:
	l32r	a10, .LCPI7_14
	add.n	a10, a13, a10
	l16ui	a10, a10, 0
	l32r	a11, .LCPI7_15
	beq	a10, a11, .LBB7_22
	movi	a11, 127
	bgeu	a11, a10, .LBB7_19
	j	.LBB7_26
.LBB7_19:
	movi.n	a11, 48
	mull	a10, a10, a11
	add.n	a10, a3, a10
	l32r	a11, .LCPI7_18
	add.n	a10, a10, a11
	l32i.n	a11, a10, 0
	movi.n	a12, 1
	and	a11, a11, a12
	beqz	a11, .LBB7_21
	l32i.n	a14, a10, 8
	l32i.n	a13, a10, 12
	movi.n	a11, 24
	ssl	a11
	s32i.n	a14, a1, 8
	src	a11, a13, a14
	l8ui	a14, a10, 44
	and	a12, a14, a12
	s32i.n	a12, a1, 28
	movi.n	a12, 4
	and	a12, a14, a12
	srli	a3, a12, 2
	movi.n	a12, 2
	and	a12, a14, a12
	srli	a12, a12, 1
	s32i.n	a12, a1, 20
	l32i.n	a12, a10, 28
	s32i.n	a12, a1, 12
	l32i.n	a12, a10, 24
	s32i.n	a12, a1, 0
	l32i.n	a14, a10, 20
	l32i.n	a12, a10, 16
	s32i.n	a12, a1, 4
	l32i.n	a12, a10, 36
	s32i.n	a12, a1, 24
	l32i.n	a10, a10, 32
	s32i.n	a10, a1, 16
	srli	a10, a13, 8
	movi.n	a12, 0
	j	.LBB7_23
.LBB7_21:
	movi.n	a8, -1
	s32i.n	a8, a2, 4
	s32i.n	a8, a2, 0
	movi.n	a8, 5
	s8i	a8, a2, 8
	retw.n
.LBB7_22:
	movi.n	a3, 0
	mov.n	a12, a3
	s32i.n	a3, a1, 20
	s32i.n	a3, a1, 28
	s32i.n	a3, a1, 16
	s32i.n	a3, a1, 24
	mov.n	a11, a3
	mov.n	a10, a3
.LBB7_23:
	s8i	a11, a2, 9
	l32i.n	a13, a1, 32
	s32i	a13, a2, 64
	s32i.n	a15, a2, 56
	l32i.n	a13, a1, 16
	s32i.n	a13, a2, 48
	l32i.n	a13, a1, 0
	s32i.n	a13, a2, 40
	s32i.n	a3, a2, 32
	l32i.n	a13, a1, 4
	s32i.n	a13, a2, 24
	l32i.n	a13, a1, 20
	s32i.n	a13, a2, 16
	l32i.n	a13, a1, 28
	s32i.n	a13, a2, 0
	s8i	a7, a2, 88
	s16i	a6, a2, 78
	l32i.n	a13, a1, 36
	s8i	a13, a2, 77
	s32i	a4, a2, 72
	l32i.n	a13, a1, 8
	s8i	a13, a2, 8
	s8i	a10, a2, 13
	extui	a13, a11, 24, 8
	s8i	a13, a2, 12
	extui	a13, a11, 16, 16
	s8i	a13, a2, 11
	srli	a11, a11, 8
	s8i	a11, a2, 10
	l32i.n	a11, a1, 44
	s32i	a11, a2, 68
	l32i.n	a11, a1, 40
	s32i.n	a11, a2, 60
	l32i.n	a11, a1, 24
	s32i.n	a11, a2, 52
	l32i.n	a11, a1, 12
	s32i.n	a11, a2, 44
	s32i.n	a12, a2, 36
	s32i.n	a14, a2, 28
	s32i.n	a12, a2, 20
	s32i.n	a12, a2, 4
	movi.n	a11, 1
	and	a12, a8, a11
	s8i	a12, a2, 82
	and	a12, a5, a11
	s8i	a12, a2, 80
	and	a9, a9, a11
	s8i	a9, a2, 76
	srli	a9, a10, 8
	s8i	a9, a2, 14
	extui	a9, a10, 16, 16
	s8i	a9, a2, 15
	srli	a9, a8, 6
	and	a9, a9, a11
	s8i	a9, a2, 87
	srli	a9, a8, 5
	and	a9, a9, a11
	s8i	a9, a2, 86
	srli	a9, a8, 3
	and	a9, a9, a11
	s8i	a9, a2, 85
	srli	a9, a8, 2
	and	a9, a9, a11
	s8i	a9, a2, 84
	srli	a9, a8, 1
	and	a9, a9, a11
	s8i	a9, a2, 83
	srli	a8, a8, 4
	and	a8, a8, a11
	s8i	a8, a2, 81
	retw.n
.LBB7_24:
	l32r	a10, .LCPI7_21
	l32r	a8, .LCPI7_22
	callx8	a8
.LBB7_25:
	l32r	a10, .LCPI7_19
	l32r	a8, .LCPI7_20
	callx8	a8
.LBB7_26:
	movi	a11, 128
	l32r	a12, .LCPI7_16
	l32r	a8, .LCPI7_17
	callx8	a8
.Lfunc_end7:
	.size	_RNvXs1_NtCsjJ35ykBksse_12wanted_round22animation_presentationINtNtB7_22presentation_instances9InstancesKj300_Kj40_Kj80_Kj10_ENtB5_13InstanceStore4viewCsiYaEfNL9qCJ_29wanted_animation_starts_check, .Lfunc_end7-_RNvXs1_NtCsjJ35ykBksse_12wanted_round22animation_presentationINtNtB7_22presentation_instances9InstancesKj300_Kj40_Kj80_Kj10_ENtB5_13InstanceStore4viewCsiYaEfNL9qCJ_29wanted_animation_starts_check

	.literal_position
	.literal .LCPI8_0, 33912
	.literal .LCPI8_1, 33926
	.literal .LCPI8_2, 24576
	.literal .LCPI8_3, 33922
	.literal .LCPI8_4, 65535
	.literal .LCPI8_5, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.68
	.literal .LCPI8_6, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.section	.text._RNvXs1_NtCsjJ35ykBksse_12wanted_round22animation_presentationINtNtB7_22presentation_instances9InstancesKj300_Kj40_Kj80_Kj10_ENtB5_13InstanceStore4viewCsiYaEfNL9qCJ_29wanted_animation_starts_check,"ax",@progbits
	.section	.text._RNvXs1_NtCsjJ35ykBksse_12wanted_round22animation_presentationINtNtB7_22presentation_instances9InstancesKj300_Kj40_Kj80_Kj10_ENtB5_13InstanceStore6retainCsiYaEfNL9qCJ_29wanted_animation_starts_check,"ax",@progbits
	.p2align	2
	.type	_RNvXs1_NtCsjJ35ykBksse_12wanted_round22animation_presentationINtNtB7_22presentation_instances9InstancesKj300_Kj40_Kj80_Kj10_ENtB5_13InstanceStore6retainCsiYaEfNL9qCJ_29wanted_animation_starts_check,@function
_RNvXs1_NtCsjJ35ykBksse_12wanted_round22animation_presentationINtNtB7_22presentation_instances9InstancesKj300_Kj40_Kj80_Kj10_ENtB5_13InstanceStore6retainCsiYaEfNL9qCJ_29wanted_animation_starts_check:
	entry	a1, 32
	mov.n	a8, a2
	movi.n	a10, 0
	l32r	a11, .LCPI8_0
	l32r	a12, .LCPI8_1
	movi.n	a2, 5
	j	.LBB8_2
.LBB8_1:
	addi	a10, a10, 32
	l32r	a9, .LCPI8_2
	beq	a10, a9, .LBB8_7
.LBB8_2:
	add.n	a9, a8, a10
	add.n	a13, a9, a12
	l8ui	a13, a13, 0
	beqi	a13, 2, .LBB8_1
	add.n	a13, a9, a11
	l32i.n	a13, a13, 0
	bne	a13, a3, .LBB8_1
	l32r	a8, .LCPI8_1
	add.n	a8, a9, a8
	l8ui	a8, a8, 0
	beqi	a8, 2, .LBB8_8
	l32r	a8, .LCPI8_3
	add.n	a8, a9, a8
	l16ui	a8, a8, 0
	l32r	a10, .LCPI8_4
	beq	a8, a10, .LBB8_9
	l32r	a10, .LCPI8_3
	add.n	a9, a9, a10
	addi.n	a8, a8, 1
	s16i	a8, a9, 0
	movi	a2, 255
.LBB8_7:
	retw.n
.LBB8_8:
	l32r	a10, .LCPI8_5
	l32r	a8, .LCPI8_6
	callx8	a8
.LBB8_9:
	movi.n	a2, 4
	retw.n
.Lfunc_end8:
	.size	_RNvXs1_NtCsjJ35ykBksse_12wanted_round22animation_presentationINtNtB7_22presentation_instances9InstancesKj300_Kj40_Kj80_Kj10_ENtB5_13InstanceStore6retainCsiYaEfNL9qCJ_29wanted_animation_starts_check, .Lfunc_end8-_RNvXs1_NtCsjJ35ykBksse_12wanted_round22animation_presentationINtNtB7_22presentation_instances9InstancesKj300_Kj40_Kj80_Kj10_ENtB5_13InstanceStore6retainCsiYaEfNL9qCJ_29wanted_animation_starts_check

	.literal_position
	.literal .LCPI9_0, 19980
	.literal .LCPI9_1, 19976
	.literal .LCPI9_2, 20000
	.literal .LCPI9_3, 13832
	.literal .LCPI9_4, 33896
	.literal .LCPI9_5, 33912
	.literal .LCPI9_6, 33926
	.literal .LCPI9_7, 24576
	.literal .LCPI9_8, 33920
	.literal .LCPI9_9, 65535
	.literal .LCPI9_10, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.70
	.literal .LCPI9_11, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI9_12, __adddf3
	.literal .LCPI9_13, __unorddf2
	.literal .LCPI9_14, 2146959360
	.literal .LCPI9_15, __nedf2
	.literal .LCPI9_16, __eqdf2
	.literal .LCPI9_17, __gedf2
	.literal .LCPI9_18, __unorddf2
	.literal .LCPI9_19, 58440
	.literal .LCPI9_20, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.69
	.literal .LCPI9_21, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI9_22, 58472
	.literal .LCPI9_23, __unorddf2
	.literal .LCPI9_24, __nedf2
	.literal .LCPI9_25, __eqdf2
	.literal .LCPI9_26, __gedf2
	.literal .LCPI9_27, __unorddf2
	.section	.text._RNvXs1_NtCsjJ35ykBksse_12wanted_round22animation_presentationINtNtB7_22presentation_instances9InstancesKj300_Kj40_Kj80_Kj10_ENtB5_13InstanceStore6retainCsiYaEfNL9qCJ_29wanted_animation_starts_check,"ax",@progbits
	.section	.text._RNvXs2_NtCsjJ35ykBksse_12wanted_round16animation_startsINtNtB7_22presentation_instances9InstancesKj300_Kj40_Kj80_Kj10_EINtB5_5OwnerKjc0_E12max_durationCsiYaEfNL9qCJ_29wanted_animation_starts_check,"ax",@progbits
	.p2align	2
	.type	_RNvXs2_NtCsjJ35ykBksse_12wanted_round16animation_startsINtNtB7_22presentation_instances9InstancesKj300_Kj40_Kj80_Kj10_EINtB5_5OwnerKjc0_E12max_durationCsiYaEfNL9qCJ_29wanted_animation_starts_check,@function
_RNvXs2_NtCsjJ35ykBksse_12wanted_round16animation_startsINtNtB7_22presentation_instances9InstancesKj300_Kj40_Kj80_Kj10_EINtB5_5OwnerKjc0_E12max_durationCsiYaEfNL9qCJ_29wanted_animation_starts_check:
	entry	a1, 80
	movi	a8, 255
	and	a4, a4, a8
	movi	a8, 146
	bgeu	a8, a4, .LBB9_1
	j	.LBB9_37
.LBB9_1:
	_slli	a8, a4, 5
	add.n	a9, a3, a8
	l32r	a8, .LCPI9_0
	add.n	a8, a9, a8
	l32i.n	a10, a8, 0
	l32r	a8, .LCPI9_1
	add.n	a8, a9, a8
	l32i.n	a14, a8, 0
	and	a10, a14, a10
	bnei	a10, -1, .LBB9_2
	j	.LBB9_37
.LBB9_2:
	s32i.n	a2, a1, 40
	l32r	a10, .LCPI9_2
	add.n	a9, a9, a10
	l32i.n	a6, a9, 0
	l32r	a9, .LCPI9_3
	add.n	a15, a3, a9
	l32i.n	a9, a8, 12
	s32i.n	a9, a1, 36
	l32i.n	a8, a8, 8
	s32i.n	a8, a1, 32
	movi.n	a2, 0
	l32r	a9, .LCPI9_4
	mov.n	a7, a2
.LBB9_3:
	mov.n	a11, a7
	mov.n	a7, a2
	mov.n	a5, a9
	j	.LBB9_5
.LBB9_4:
	addi	a5, a5, 32
	l32r	a8, .LCPI9_22
	bne	a5, a8, .LBB9_5
	j	.LBB9_38
.LBB9_5:
	add.n	a8, a3, a5
	l8ui	a9, a8, 30
	beqi	a9, 2, .LBB9_4
	l8ui	a9, a8, 28
	bne	a9, a4, .LBB9_4
	l32i.n	a9, a8, 20
	bne	a9, a6, .LBB9_4
	l32i.n	a8, a8, 16
	addi	a12, a5, 32
	movi.n	a9, 0
	j	.LBB9_10
.LBB9_9:
	addi	a9, a9, 32
	l32r	a10, .LCPI9_7
	bne	a9, a10, .LBB9_10
	j	.LBB9_51
.LBB9_10:
	add.n	a10, a3, a9
	l32r	a13, .LCPI9_6
	add.n	a13, a10, a13
	l8ui	a13, a13, 0
	beqi	a13, 2, .LBB9_9
	l32r	a13, .LCPI9_5
	add.n	a13, a10, a13
	l32i.n	a13, a13, 0
	bne	a13, a8, .LBB9_9
	l32r	a8, .LCPI9_6
	add.n	a8, a10, a8
	l8ui	a8, a8, 0
	bnei	a8, 2, .LBB9_13
	j	.LBB9_54
.LBB9_13:
	l32r	a8, .LCPI9_8
	add.n	a8, a10, a8
	l16ui	a10, a8, 0
	movi.n	a2, 0
	l32r	a8, .LCPI9_9
	s32i.n	a14, a1, 12
	s32i.n	a15, a1, 8
	s32i.n	a12, a1, 4
	s32i.n	a11, a1, 28
	beq	a10, a8, .LBB9_18
	movi	a8, 127
	bgeu	a8, a10, .LBB9_15
	j	.LBB9_56
.LBB9_15:
	movi.n	a8, 48
	mull	a8, a10, a8
	add.n	a8, a15, a8
	l32i.n	a10, a8, 0
	movi.n	a9, 1
	and	a10, a10, a9
	beqz	a10, .LBB9_51
	l8ui	a10, a8, 44
	and	a9, a10, a9
	movi.n	a13, 0
	bne	a9, a13, .LBB9_19
	mov.n	a12, a13
	j	.LBB9_20
.LBB9_18:
	mov.n	a9, a2
	mov.n	a13, a2
	j	.LBB9_23
.LBB9_19:
	l32i.n	a12, a8, 8
.LBB9_20:
	beq	a9, a13, .LBB9_22
	l32i.n	a13, a8, 12
.LBB9_22:
	l32i.n	a10, a8, 32
	l32i.n	a11, a8, 36
	l32r	a8, .LCPI9_12
	callx8	a8
	mov.n	a9, a10
	mov.n	a13, a11
	l32i.n	a11, a1, 28
.LBB9_23:
	l32r	a8, .LCPI9_13
	mov.n	a10, a7
	s32i.n	a9, a1, 20
	mov.n	a12, a9
	s32i.n	a13, a1, 24
	callx8	a8
	bnez	a10, .LBB9_36
	movi.n	a2, 0
	l32r	a8, .LCPI9_15
	s32i.n	a7, a1, 16
	mov.n	a10, a7
	l32i.n	a11, a1, 28
	mov.n	a12, a2
	mov.n	a13, a2
	callx8	a8
	bnez	a10, .LBB9_26
	movi.n	a12, 0
	l32r	a8, .LCPI9_16
	l32i.n	a10, a1, 20
	l32i.n	a11, a1, 24
	mov.n	a13, a12
	callx8	a8
	mov.n	a7, a2
	beqz	a10, .LBB9_33
.LBB9_26:
	l32r	a8, .LCPI9_17
	l32i.n	a10, a1, 20
	l32i.n	a11, a1, 24
	l32i.n	a12, a1, 16
	l32i.n	a7, a1, 28
	mov.n	a13, a7
	callx8	a8
	mov.n	a11, a7
	mov.n	a7, a10
	movi.n	a2, -1
	mov.n	a8, a11
	bge	a2, a7, .LBB9_28
	l32i.n	a8, a1, 24
.LBB9_28:
	s32i.n	a8, a1, 0
	l32r	a8, .LCPI9_18
	l32i.n	a10, a1, 16
	mov.n	a12, a10
	mov.n	a13, a11
	callx8	a8
	movi.n	a8, 0
	l32i.n	a11, a1, 24
	beq	a10, a8, .LBB9_34
	l32i.n	a9, a1, 20
	blt	a2, a7, .LBB9_35
.LBB9_30:
	bne	a10, a8, .LBB9_32
.LBB9_31:
	l32i.n	a9, a1, 16
.LBB9_32:
	mov.n	a2, a9
	mov.n	a7, a11
.LBB9_33:
	l32r	a8, .LCPI9_19
	l32i.n	a14, a1, 12
	l32i.n	a15, a1, 8
	l32i.n	a9, a1, 4
	beq	a5, a8, .LBB9_39
	j	.LBB9_3
.LBB9_34:
	l32i.n	a11, a1, 0
	l32i.n	a9, a1, 20
	bge	a2, a7, .LBB9_30
.LBB9_35:
	s32i.n	a9, a1, 16
	beq	a10, a8, .LBB9_31
	j	.LBB9_32
.LBB9_36:
	l32r	a7, .LCPI9_14
	j	.LBB9_33
.LBB9_37:
	movi.n	a8, 3
	s8i	a8, a2, 1
	movi.n	a8, 1
	s8i	a8, a2, 0
	retw.n
.LBB9_38:
	mov.n	a2, a7
	mov.n	a7, a11
.LBB9_39:
	movi.n	a8, 1
	and	a8, a14, a8
	beqz	a8, .LBB9_49
	l32r	a8, .LCPI9_23
	mov.n	a10, a2
	mov.n	a11, a7
	l32i.n	a3, a1, 32
	mov.n	a12, a3
	l32i.n	a4, a1, 36
	mov.n	a13, a4
	callx8	a8
	bnez	a10, .LBB9_55
	movi.n	a6, 0
	l32r	a8, .LCPI9_24
	mov.n	a10, a3
	mov.n	a11, a4
	mov.n	a12, a6
	mov.n	a13, a6
	callx8	a8
	bnez	a10, .LBB9_43
	movi.n	a12, 0
	l32r	a8, .LCPI9_25
	mov.n	a10, a2
	mov.n	a11, a7
	mov.n	a13, a12
	callx8	a8
	mov.n	a8, a6
	beqz	a10, .LBB9_50
.LBB9_43:
	l32r	a8, .LCPI9_26
	mov.n	a10, a2
	mov.n	a11, a7
	mov.n	a12, a3
	mov.n	a13, a4
	callx8	a8
	mov.n	a6, a10
	movi.n	a5, -1
	bge	a5, a6, .LBB9_45
	mov.n	a4, a7
.LBB9_45:
	l32r	a8, .LCPI9_27
	mov.n	a10, a3
	l32i.n	a11, a1, 36
	mov.n	a12, a3
	mov.n	a13, a11
	callx8	a8
	movi.n	a8, 0
	beq	a10, a8, .LBB9_52
	blt	a5, a6, .LBB9_53
.LBB9_47:
	bne	a10, a8, .LBB9_49
.LBB9_48:
	mov.n	a2, a3
.LBB9_49:
	mov.n	a6, a2
	mov.n	a8, a7
.LBB9_50:
	l32i.n	a2, a1, 40
	s32i.n	a6, a2, 8
	s32i.n	a8, a2, 12
	movi.n	a8, 0
	s8i	a8, a2, 0
	retw.n
.LBB9_51:
	movi.n	a8, 5
	l32i.n	a2, a1, 40
	s8i	a8, a2, 1
	movi.n	a8, 1
	s8i	a8, a2, 0
	retw.n
.LBB9_52:
	mov.n	a7, a4
	bge	a5, a6, .LBB9_47
.LBB9_53:
	mov.n	a3, a2
	beq	a10, a8, .LBB9_48
	j	.LBB9_49
.LBB9_54:
	l32r	a10, .LCPI9_20
	l32r	a8, .LCPI9_21
	callx8	a8
.LBB9_55:
	l32r	a8, .LCPI9_14
	movi.n	a6, 0
	j	.LBB9_50
.LBB9_56:
	movi	a11, 128
	l32r	a12, .LCPI9_10
	l32r	a8, .LCPI9_11
	callx8	a8
.Lfunc_end9:
	.size	_RNvXs2_NtCsjJ35ykBksse_12wanted_round16animation_startsINtNtB7_22presentation_instances9InstancesKj300_Kj40_Kj80_Kj10_EINtB5_5OwnerKjc0_E12max_durationCsiYaEfNL9qCJ_29wanted_animation_starts_check, .Lfunc_end9-_RNvXs2_NtCsjJ35ykBksse_12wanted_round16animation_startsINtNtB7_22presentation_instances9InstancesKj300_Kj40_Kj80_Kj10_EINtB5_5OwnerKjc0_E12max_durationCsiYaEfNL9qCJ_29wanted_animation_starts_check

	.literal_position
	.literal .LCPI10_0, 11408
	.section	.text._RNvXs2_NtCsjJ35ykBksse_12wanted_round16animation_startsINtNtB7_22presentation_instances9InstancesKj300_Kj40_Kj80_Kj10_EINtB5_5OwnerKjc0_E12max_durationCsiYaEfNL9qCJ_29wanted_animation_starts_check,"ax",@progbits
	.section	.text.wanted_current_cells_bytes,"ax",@progbits
	.global	wanted_current_cells_bytes
	.p2align	2
	.type	wanted_current_cells_bytes,@function
wanted_current_cells_bytes:
	entry	a1, 32
	l32r	a2, .LCPI10_0
	retw.n
.Lfunc_end10:
	.size	wanted_current_cells_bytes, .Lfunc_end10-wanted_current_cells_bytes

	.literal_position
	.literal .LCPI11_0, 58488
	.section	.text.wanted_current_cells_bytes,"ax",@progbits
	.section	.text.wanted_current_instances_bytes,"ax",@progbits
	.global	wanted_current_instances_bytes
	.p2align	2
	.type	wanted_current_instances_bytes,@function
wanted_current_instances_bytes:
	entry	a1, 32
	l32r	a2, .LCPI11_0
	retw.n
.Lfunc_end11:
	.size	wanted_current_instances_bytes, .Lfunc_end11-wanted_current_instances_bytes

	.literal_position
	.literal .LCPI12_0, 360224
	.section	.text.wanted_current_instances_bytes,"ax",@progbits
	.section	.text.wanted_current_lines_bytes,"ax",@progbits
	.global	wanted_current_lines_bytes
	.p2align	2
	.type	wanted_current_lines_bytes,@function
wanted_current_lines_bytes:
	entry	a1, 32
	l32r	a2, .LCPI12_0
	retw.n
.Lfunc_end12:
	.size	wanted_current_lines_bytes, .Lfunc_end12-wanted_current_lines_bytes

	.literal_position
	.literal .LCPI13_0, 65936
	.section	.text.wanted_current_lines_bytes,"ax",@progbits
	.section	.text.wanted_current_symbols_bytes,"ax",@progbits
	.global	wanted_current_symbols_bytes
	.p2align	2
	.type	wanted_current_symbols_bytes,@function
wanted_current_symbols_bytes:
	entry	a1, 32
	l32r	a2, .LCPI13_0
	retw.n
.Lfunc_end13:
	.size	wanted_current_symbols_bytes, .Lfunc_end13-wanted_current_symbols_bytes

	.literal_position
	.literal .LCPI14_0, 298784
	.section	.text.wanted_current_symbols_bytes,"ax",@progbits
	.section	.text.wanted_current_texts_bytes,"ax",@progbits
	.global	wanted_current_texts_bytes
	.p2align	2
	.type	wanted_current_texts_bytes,@function
wanted_current_texts_bytes:
	entry	a1, 32
	l32r	a2, .LCPI14_0
	retw.n
.Lfunc_end14:
	.size	wanted_current_texts_bytes, .Lfunc_end14-wanted_current_texts_bytes

	.literal_position
	.literal .LCPI15_0, 12880
	.section	.text.wanted_current_texts_bytes,"ax",@progbits
	.section	.text.wanted_current_timers_bytes,"ax",@progbits
	.global	wanted_current_timers_bytes
	.p2align	2
	.type	wanted_current_timers_bytes,@function
wanted_current_timers_bytes:
	entry	a1, 32
	l32r	a2, .LCPI15_0
	retw.n
.Lfunc_end15:
	.size	wanted_current_timers_bytes, .Lfunc_end15-wanted_current_timers_bytes

	.literal_position
	.literal .LCPI16_0, 16520
	.literal .LCPI16_1, 16512
	.literal .LCPI16_2, 16516
	.literal .LCPI16_3, 4096
	.literal .LCPI16_4, 1048575
	.literal .LCPI16_5, 2147483647
	.literal .LCPI16_6, -1048576
	.literal .LCPI16_7, 2145386496
	.literal .LCPI16_8, 19980
	.literal .LCPI16_9, 19976
	.literal .LCPI16_10, __eqdf2
	.literal .LCPI16_11, 58480
	.literal .LCPI16_12, 58472
	.literal .LCPI16_13, 33926
	.literal .LCPI16_14, 24576
	.literal .LCPI16_15, 58476
	.literal .LCPI16_16, memcmp
	.literal .LCPI16_17, 13824
	.literal .LCPI16_18, 13828
	.literal .LCPI16_19, memcpy
	.literal .LCPI16_20, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.62
	.literal .LCPI16_21, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI16_22, 25228
	.literal .LCPI16_23, 25224
	.literal .LCPI16_24, 25196
	.literal .LCPI16_25, 25192
	.literal .LCPI16_26, 25180
	.literal .LCPI16_27, 25176
	.literal .LCPI16_28, 25164
	.literal .LCPI16_29, 25160
	.literal .LCPI16_30, 25148
	.literal .LCPI16_31, 25144
	.literal .LCPI16_32, 25132
	.literal .LCPI16_33, 25128
	.literal .LCPI16_34, 25116
	.literal .LCPI16_35, 25112
	.literal .LCPI16_36, 25100
	.literal .LCPI16_37, 25096
	.literal .LCPI16_38, 25084
	.literal .LCPI16_39, 25080
	.literal .LCPI16_40, 25068
	.literal .LCPI16_41, 25064
	.literal .LCPI16_42, 25052
	.literal .LCPI16_43, 25048
	.literal .LCPI16_44, 25036
	.literal .LCPI16_45, 25032
	.literal .LCPI16_46, 25020
	.literal .LCPI16_47, 25016
	.literal .LCPI16_48, 25004
	.literal .LCPI16_49, 25000
	.literal .LCPI16_50, 24988
	.literal .LCPI16_51, 24984
	.literal .LCPI16_52, 24972
	.literal .LCPI16_53, 24968
	.literal .LCPI16_54, 24956
	.literal .LCPI16_55, 24952
	.literal .LCPI16_56, 24940
	.literal .LCPI16_57, 24936
	.literal .LCPI16_58, 24924
	.literal .LCPI16_59, 24920
	.literal .LCPI16_60, 24908
	.literal .LCPI16_61, 24904
	.literal .LCPI16_62, 24892
	.literal .LCPI16_63, 24888
	.literal .LCPI16_64, 24876
	.literal .LCPI16_65, 24872
	.literal .LCPI16_66, 24860
	.literal .LCPI16_67, 24856
	.literal .LCPI16_68, 24844
	.literal .LCPI16_69, 24840
	.literal .LCPI16_70, 24828
	.literal .LCPI16_71, 24824
	.literal .LCPI16_72, 24812
	.literal .LCPI16_73, 24808
	.literal .LCPI16_74, 24796
	.literal .LCPI16_75, 24792
	.literal .LCPI16_76, 24780
	.literal .LCPI16_77, 24776
	.literal .LCPI16_78, 24764
	.literal .LCPI16_79, 24760
	.literal .LCPI16_80, 24748
	.literal .LCPI16_81, 24744
	.literal .LCPI16_82, 24732
	.literal .LCPI16_83, 24728
	.literal .LCPI16_84, 24716
	.literal .LCPI16_85, 24712
	.literal .LCPI16_86, 24700
	.literal .LCPI16_87, 24696
	.literal .LCPI16_88, 24692
	.literal .LCPI16_89, 24688
	.literal .LCPI16_90, 24684
	.literal .LCPI16_91, 24680
	.literal .LCPI16_92, 25250
	.literal .LCPI16_93, 25249
	.literal .LCPI16_94, 25248
	.literal .LCPI16_95, 25244
	.literal .LCPI16_96, 25240
	.literal .LCPI16_97, 25236
	.literal .LCPI16_98, 25232
	.literal .LCPI16_99, 25218
	.literal .LCPI16_100, 25217
	.literal .LCPI16_101, 25216
	.literal .LCPI16_102, 25208
	.literal .LCPI16_103, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.25
	.literal .LCPI16_104, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI16_105, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.26
	.literal .LCPI16_106, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI16_107, 9088
	.literal .LCPI16_108, memset
	.literal .LCPI16_109, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.27
	.literal .LCPI16_110, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.section	.text.wanted_current_timers_bytes,"ax",@progbits
	.section	.text.wanted_parent_begin,"ax",@progbits
	.global	wanted_parent_begin
	.p2align	2
	.type	wanted_parent_begin,@function
wanted_parent_begin:
	entry	a1, 128
	s32i	a2, a1, 84
	l32r	a8, .LCPI16_1
	add.n	a8, a3, a8
	l32i.n	a9, a8, 0
	movi.n	a2, 0
	bnei	a9, 16, .LBB16_1
	j	.LBB16_63
.LBB16_1:
	l32r	a8, .LCPI16_0
	add.n	a8, a3, a8
	l32i.n	a15, a8, 0
	bnei	a15, -1, .LBB16_2
	j	.LBB16_63
.LBB16_2:
	s32i	a6, a1, 72
	s32i	a4, a1, 80
	s32i	a5, a1, 76
	s32i	a9, a1, 68
	l32r	a8, .LCPI16_2
	add.n	a8, a3, a8
	l32i.n	a14, a8, 0
	bnei	a14, -1, .LBB16_3
	j	.LBB16_63
.LBB16_3:
	l32i	a8, a1, 132
	s32i	a8, a1, 64
	l32i	a4, a1, 128
	l32i	a13, a1, 144
	l32i	a12, a1, 140
	l32i	a11, a1, 136
	addmi	a7, a3, 4096
	mov.n	a8, a2
.LBB16_4:
	add.n	a5, a3, a8
	l32i.n	a9, a5, 4
	l32i.n	a10, a5, 0
	and	a9, a10, a9
	beqi	a9, -1, .LBB16_6
	addi	a8, a8, 32
	l32r	a9, .LCPI16_3
	bne	a8, a9, .LBB16_4
	j	.LBB16_63
.LBB16_6:
	s32i.n	a7, a1, 36
	s32i.n	a12, a1, 44
	s32i.n	a11, a1, 48
	l32i.n	a6, a13, 0
	movi.n	a7, 0
	movi.n	a9, 2
	bltu	a6, a9, .LBB16_8
	mov.n	a10, a7
	l32i.n	a8, a13, 4
	bne	a8, a7, .LBB16_9
	j	.LBB16_10
.LBB16_8:
	movi.n	a10, 1
	l32i.n	a8, a13, 4
	beq	a8, a7, .LBB16_10
.LBB16_9:
	mov.n	a10, a7
.LBB16_10:
	s32i.n	a8, a1, 56
	s32i.n	a4, a1, 32
	s32i.n	a13, a1, 40
	beqz	a10, .LBB16_12
	mov.n	a4, a7
	mov.n	a2, a7
	j	.LBB16_25
.LBB16_12:
	l32i.n	a8, a13, 8
	movi.n	a4, 1
	movi.n	a2, 0
	mov.n	a10, a4
	beq	a8, a2, .LBB16_14
	mov.n	a10, a2
.LBB16_14:
	l32i.n	a9, a13, 12
	s32i.n	a9, a1, 60
	sub	a11, a9, a10
	l32r	a12, .LCPI16_4
	mov.n	a13, a4
	bgeu	a11, a12, .LBB16_15
	j	.LBB16_30
.LBB16_15:
	mov.n	a13, a2
	mov.n	a10, a4
	bne	a8, a2, .LBB16_16
	j	.LBB16_31
.LBB16_16:
	s32i.n	a8, a1, 52
	beq	a11, a12, .LBB16_18
.LBB16_17:
	mov.n	a10, a13
.LBB16_18:
	mov.n	a8, a14
	l32r	a11, .LCPI16_5
	l32i.n	a9, a1, 60
	and	a11, a9, a11
	l32i.n	a12, a1, 52
	or	a12, a12, a11
	mov.n	a13, a4
	beq	a12, a2, .LBB16_20
	mov.n	a13, a2
.LBB16_20:
	movi.n	a14, -1
	mov.n	a12, a4
	l32i.n	a9, a1, 60
	blt	a14, a9, .LBB16_22
	mov.n	a12, a2
.LBB16_22:
	or	a10, a13, a10
	l32r	a13, .LCPI16_6
	add.n	a13, a11, a13
	l32r	a14, .LCPI16_7
	mov.n	a11, a4
	bltu	a13, a14, .LBB16_24
	mov.n	a11, a2
.LBB16_24:
	and	a11, a11, a12
	or	a10, a10, a11
	mov.n	a14, a8
	beqi	a10, 1, .LBB16_25
	j	.LBB16_63
.LBB16_25:
	mov.n	a9, a6
	movi	a10, 255
	l32i	a8, a1, 76
	and	a10, a8, a10
	movi	a11, 146
	bgeu	a11, a10, .LBB16_26
	j	.LBB16_46
.LBB16_26:
	_slli	a10, a10, 5
	l32i	a8, a1, 80
	add.n	a10, a8, a10
	l32r	a11, .LCPI16_8
	add.n	a11, a10, a11
	l32i.n	a13, a11, 0
	l32r	a11, .LCPI16_9
	add.n	a11, a10, a11
	l32i.n	a12, a11, 0
	and	a10, a12, a13
	bnei	a10, -1, .LBB16_27
	j	.LBB16_46
.LBB16_27:
	movi.n	a10, 1
	and	a12, a12, a10
	s32i.n	a15, a1, 28
	beqz	a12, .LBB16_32
	movi.n	a8, 1
	and	a8, a4, a8
	beqz	a8, .LBB16_46
	s32i.n	a2, a1, 16
	l32i.n	a13, a11, 12
	l32i.n	a12, a11, 8
	l32r	a8, .LCPI16_10
	l32i.n	a10, a1, 52
	l32i.n	a11, a1, 60
	mov.n	a6, a4
	mov.n	a4, a14
	callx8	a8
	mov.n	a14, a4
	mov.n	a4, a6
	beqz	a10, .LBB16_39
	j	.LBB16_46
.LBB16_30:
	mov.n	a10, a4
	beq	a8, a2, .LBB16_31
	j	.LBB16_16
.LBB16_31:
	mov.n	a10, a2
	s32i.n	a8, a1, 52
	beq	a11, a12, .LBB16_74
	j	.LBB16_17
.LBB16_74:
	j	.LBB16_18
.LBB16_32:
	s32i.n	a2, a1, 16
	movi.n	a2, 0
	mov.n	a11, a10
	bltu	a10, a9, .LBB16_36
	mov.n	a11, a2
	l32i.n	a8, a1, 56
	beq	a8, a2, .LBB16_37
.LBB16_34:
	beq	a8, a2, .LBB16_38
.LBB16_35:
	mov.n	a11, a10
	bnez	a11, .LBB16_63
	j	.LBB16_39
.LBB16_36:
	l32i.n	a8, a1, 56
	bne	a8, a2, .LBB16_34
.LBB16_37:
	mov.n	a10, a2
	bne	a8, a2, .LBB16_35
.LBB16_38:
	bnez	a11, .LBB16_63
.LBB16_39:
	l32r	a8, .LCPI16_12
	l32i	a9, a1, 80
	add.n	a8, a9, a8
	l32i.n	a13, a8, 0
	beqi	a13, 16, .LBB16_46
	l32r	a8, .LCPI16_11
	add.n	a8, a9, a8
	l32i.n	a12, a8, 0
	mov.n	a2, a7
	bnei	a12, -1, .LBB16_41
	j	.LBB16_63
.LBB16_41:
	l32r	a8, .LCPI16_13
	l32i	a9, a1, 80
	add.n	a8, a9, a8
	movi.n	a2, 0
	l32r	a9, .LCPI16_14
	mov.n	a10, a2
.LBB16_42:
	bne	a10, a9, .LBB16_43
	j	.LBB16_63
.LBB16_43:
	add.n	a11, a8, a10
	l8ui	a11, a11, 0
	addi	a10, a10, 32
	bnei	a11, 2, .LBB16_42
	l32r	a8, .LCPI16_15
	l32i	a9, a1, 80
	add.n	a8, a9, a8
	l32i.n	a8, a8, 0
	bnei	a8, -1, .LBB16_45
	j	.LBB16_63
.LBB16_45:
	s32i.n	a13, a1, 4
	s32i.n	a12, a1, 8
	s32i.n	a4, a1, 0
	l32i	a11, a1, 72
	l32i	a8, a11, 192
	s32i.n	a8, a1, 12
	movi.n	a4, 0
	movi	a15, 216
	movi.n	a2, 1
	movi	a8, 192
	s32i.n	a8, a1, 24
	l32r	a8, .LCPI16_16
	s32i.n	a8, a1, 20
	l32i	a12, a1, 80
	s32i.n	a2, a1, 56
	j	.LBB16_48
.LBB16_46:
	mov.n	a2, a7
	l32i	a8, a1, 84
	s32i.n	a2, a8, 0
	retw.n
.LBB16_47:
	add.n	a4, a4, a15
	l32r	a8, .LCPI16_17
	bne	a4, a8, .LBB16_48
	j	.LBB16_57
.LBB16_48:
	add.n	a7, a12, a4
	l32i.n	a8, a7, 0
	and	a8, a8, a2
	beqz	a8, .LBB16_47
	addi	a10, a7, 16
	l32i.n	a12, a1, 24
	mov.n	a2, a14
	mov.n	a6, a15
	l32i.n	a8, a1, 20
	callx8	a8
	mov.n	a15, a6
	l32i	a11, a1, 72
	l32i	a12, a1, 80
	mov.n	a14, a2
	l32i.n	a2, a1, 56
	l32i.n	a13, a1, 28
	bnez	a10, .LBB16_47
	l32i	a8, a7, 208
	l32i.n	a10, a1, 12
	bne	a8, a10, .LBB16_47
	l32i.n	a4, a7, 12
	l32i.n	a15, a7, 8
	movi.n	a2, 0
	movi.n	a8, 1
	mov.n	a9, a2
	j	.LBB16_53
.LBB16_52:
	add.n	a9, a9, a6
	l32r	a10, .LCPI16_17
	l32i	a12, a1, 80
	beq	a9, a10, .LBB16_63
.LBB16_53:
	add.n	a10, a12, a9
	l32i.n	a11, a10, 0
	and	a11, a11, a8
	beqz	a11, .LBB16_52
	l32i.n	a11, a10, 12
	xor	a11, a11, a4
	l32i.n	a12, a10, 8
	xor	a12, a12, a15
	or	a11, a12, a11
	bnez	a11, .LBB16_52
	l32i	a8, a10, 212
	beqi	a8, -1, .LBB16_63
	s32i.n	a4, a1, 12
	s32i.n	a15, a1, 20
	addi.n	a8, a8, 1
	s32i	a8, a10, 212
	l32r	a8, .LCPI16_12
	l32i	a10, a1, 80
	add.n	a8, a10, a8
	l32i.n	a8, a8, 0
	s32i.n	a8, a1, 4
	l32r	a8, .LCPI16_11
	add.n	a8, a10, a8
	l32i.n	a8, a8, 0
	s32i.n	a8, a1, 8
	j	.LBB16_65
.LBB16_57:
	addmi	a4, a12, 13824
	l32i.n	a13, a4, 0
	addi.n	a9, a13, 1
	movi.n	a2, 0
	beq	a9, a2, .LBB16_59
	s32i.n	a2, a1, 56
.LBB16_59:
	l32r	a8, .LCPI16_18
	add.n	a8, a12, a8
	l32i.n	a12, a8, 0
	l32i.n	a8, a1, 56
	add.n	a8, a12, a8
	s32i.n	a9, a1, 56
	s32i.n	a8, a1, 24
	or	a8, a9, a8
	beqz	a8, .LBB16_63
	mov.n	a8, a2
	l32i	a11, a1, 80
.LBB16_61:
	add.n	a7, a11, a8
	l32i.n	a9, a7, 4
	l32i.n	a10, a7, 0
	or	a9, a10, a9
	beqz	a9, .LBB16_64
	add.n	a8, a8, a15
	l32r	a9, .LCPI16_17
	bne	a8, a9, .LBB16_61
.LBB16_63:
	l32i	a8, a1, 84
	s32i.n	a2, a8, 0
	retw.n
.LBB16_64:
	s32i.n	a12, a1, 12
	s32i.n	a12, a7, 12
	s32i.n	a13, a1, 20
	s32i.n	a13, a7, 8
	movi.n	a8, 0
	s32i.n	a8, a7, 4
	mov.n	a2, a4
	movi.n	a4, 1
	s32i.n	a4, a7, 0
	addi	a10, a7, 16
	movi	a12, 196
	l32r	a8, .LCPI16_19
	l32i	a11, a1, 72
	mov.n	a6, a14
	callx8	a8
	l32i	a10, a1, 80
	mov.n	a14, a6
	l32i.n	a13, a1, 28
	s32i	a4, a7, 212
	l32i.n	a8, a1, 56
	s32i.n	a8, a2, 0
	l32r	a8, .LCPI16_18
	add.n	a8, a10, a8
	l32i.n	a9, a1, 24
	s32i.n	a9, a8, 0
.LBB16_65:
	l32r	a8, .LCPI16_11
	add.n	a8, a10, a8
	l32i.n	a6, a1, 8
	addi.n	a9, a6, 1
	s32i.n	a9, a8, 0
	mov.n	a4, a10
	l32i.n	a11, a1, 48
	l32i.n	a12, a1, 44
	l32i.n	a15, a1, 36
	l32i.n	a10, a1, 4
	bltui	a10, 16, .LBB16_66
	j	.LBB16_71
.LBB16_66:
	movi	a8, 576
	mull	a8, a10, a8
	add.n	a9, a4, a8
	l32r	a8, .LCPI16_22
	add.n	a8, a9, a8
	l32i	a10, a1, 64
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI16_23
	add.n	a8, a9, a8
	l32i.n	a10, a1, 32
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI16_24
	add.n	a10, a9, a8
	movi.n	a8, 0
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_25
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_26
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_27
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_28
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_29
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_30
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_31
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_32
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_33
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_34
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_35
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_36
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_37
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_38
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_39
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_40
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_41
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_42
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_43
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_44
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_45
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_46
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_47
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_48
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_49
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_50
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_51
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_52
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_53
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_54
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_55
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_56
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_57
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_58
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_59
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_60
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_61
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_62
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_63
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_64
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_65
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_66
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_67
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_68
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_69
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_70
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_71
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_72
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_73
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_74
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_75
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_76
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_77
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_78
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_79
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_80
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_81
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_82
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_83
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_84
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_85
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_86
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_87
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_88
	add.n	a10, a9, a10
	l32i.n	a7, a1, 12
	s32i.n	a7, a10, 0
	l32r	a10, .LCPI16_89
	add.n	a10, a9, a10
	l32i.n	a7, a1, 20
	s32i.n	a7, a10, 0
	l32r	a10, .LCPI16_90
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_91
	add.n	a10, a9, a10
	movi.n	a2, 1
	s32i.n	a2, a10, 0
	l32r	a10, .LCPI16_92
	add.n	a10, a9, a10
	s8i	a8, a10, 0
	l32r	a10, .LCPI16_93
	add.n	a10, a9, a10
	l32i	a7, a1, 76
	s8i	a7, a10, 0
	l32r	a10, .LCPI16_94
	add.n	a10, a9, a10
	s8i	a2, a10, 0
	l32r	a10, .LCPI16_95
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_96
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_97
	add.n	a10, a9, a10
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_98
	add.n	a10, a9, a10
	s32i.n	a6, a10, 0
	l32r	a10, .LCPI16_99
	add.n	a10, a9, a10
	s8i	a12, a10, 0
	l32r	a10, .LCPI16_100
	add.n	a10, a9, a10
	s8i	a11, a10, 0
	l32r	a10, .LCPI16_101
	add.n	a10, a9, a10
	s8i	a8, a10, 0
	l32r	a10, .LCPI16_102
	add.n	a9, a9, a10
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI16_12
	add.n	a9, a4, a9
	l32i.n	a10, a9, 0
	addi.n	a10, a10, 1
	s32i.n	a10, a9, 0
	l32r	a9, .LCPI16_2
	add.n	a9, a3, a9
	addi.n	a10, a14, 1
	s32i.n	a10, a9, 0
	l32i.n	a9, a1, 52
	s32i.n	a9, a5, 8
	l32i.n	a9, a1, 0
	s32i.n	a9, a5, 0
	s8i	a8, a5, 30
	s8i	a8, a5, 29
	s8i	a7, a5, 28
	s32i.n	a14, a5, 24
	s32i.n	a8, a5, 16
	l32i.n	a9, a1, 60
	s32i.n	a9, a5, 12
	l32i.n	a9, a1, 16
	s32i.n	a9, a5, 4
	l32r	a9, .LCPI16_0
	add.n	a9, a3, a9
	addi.n	a10, a13, 1
	s32i.n	a10, a9, 0
	movi.n	a9, 15
	l32i	a10, a1, 68
	bgeu	a9, a10, .LBB16_67
	j	.LBB16_72
.LBB16_67:
	movi.n	a9, 56
	mull	a10, a10, a9
	add.n	a10, a15, a10
	s32i.n	a8, a10, 0
	s8i	a8, a10, 50
	s8i	a8, a10, 48
	s32i.n	a14, a10, 44
	s32i.n	a13, a10, 40
	s8i	a8, a10, 32
	s32i.n	a8, a10, 24
	s8i	a8, a10, 18
	s16i	a8, a10, 16
	s32i.n	a8, a10, 4
	l32r	a8, .LCPI16_1
	add.n	a8, a3, a8
	l32i.n	a10, a8, 0
	addi.n	a11, a10, 1
	s32i.n	a11, a8, 0
	bltui	a10, 16, .LBB16_68
	j	.LBB16_73
.LBB16_68:
	mov.n	a7, a14
	mull	a8, a10, a9
	add.n	a8, a15, a8
	l32i.n	a9, a8, 4
	l32i.n	a11, a8, 0
	and	a9, a11, a9
	l32i.n	a11, a1, 40
	l32i.n	a12, a1, 8
	beqi	a9, -1, .LBB16_70
	s32i.n	a12, a8, 28
	s32i.n	a2, a8, 24
	l32i.n	a9, a11, 0
	s32i.n	a9, a8, 0
	l32i.n	a9, a11, 4
	s32i.n	a9, a8, 4
	l32i.n	a9, a11, 8
	s32i.n	a9, a8, 8
	l32i.n	a9, a11, 12
	s32i.n	a9, a8, 12
	l32i.n	a9, a11, 16
	s32i.n	a9, a8, 16
	l32i.n	a9, a11, 20
	s32i.n	a9, a8, 20
	l32i.n	a9, a1, 44
	s8i	a9, a8, 49
	l32i.n	a9, a1, 48
	s8i	a9, a8, 48
	movi	a8, 464
	mull	a8, a10, a8
	add.n	a8, a3, a8
	l32r	a9, .LCPI16_107
	add.n	a10, a8, a9
	movi.n	a11, 0
	movi	a12, 460
	l32r	a8, .LCPI16_108
	callx8	a8
	l32i	a9, a1, 84
	l32i.n	a8, a1, 28
	s32i.n	a8, a9, 8
	s32i.n	a7, a9, 4
	l32i	a8, a1, 84
	s32i.n	a2, a8, 0
	retw.n
.LBB16_70:
	l32r	a10, .LCPI16_109
	l32r	a8, .LCPI16_110
	callx8	a8
.LBB16_71:
	movi.n	a11, 16
	l32r	a12, .LCPI16_20
	l32r	a8, .LCPI16_21
	callx8	a8
.LBB16_72:
	movi.n	a11, 16
	l32r	a12, .LCPI16_103
	l32r	a8, .LCPI16_104
	callx8	a8
.LBB16_73:
	movi.n	a11, 16
	l32r	a12, .LCPI16_105
	l32r	a8, .LCPI16_106
	callx8	a8
.Lfunc_end16:
	.size	wanted_parent_begin, .Lfunc_end16-wanted_parent_begin

	.literal_position
	.literal .LCPI17_0, 4992
	.literal .LCPI17_1, 4996
	.literal .LCPI17_2, 4096
	.literal .LCPI17_3, 16520
	.literal .LCPI17_4, 16512
	.literal .LCPI17_5, 5000
	.literal .LCPI17_6, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.25
	.literal .LCPI17_7, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI17_8, 4146
	.literal .LCPI17_9, 4144
	.literal .LCPI17_10, 4140
	.literal .LCPI17_11, 4136
	.literal .LCPI17_12, 4132
	.literal .LCPI17_13, 4128
	.literal .LCPI17_14, 4120
	.literal .LCPI17_15, 4114
	.literal .LCPI17_16, 4112
	.literal .LCPI17_17, 4100
	.section	.text.wanted_parent_begin,"ax",@progbits
	.section	.text.wanted_parent_done,"ax",@progbits
	.global	wanted_parent_done
	.p2align	2
	.type	wanted_parent_done,@function
wanted_parent_done:
	entry	a1, 32
	movi.n	a9, 0
	l32r	a8, .LCPI17_0
	movi.n	a11, 1
	mov.n	a10, a9
	j	.LBB17_2
.LBB17_1:
	addi	a10, a10, 16
	l32r	a12, .LCPI17_2
	bne	a10, a12, .LBB17_2
	j	.LBB17_10
.LBB17_2:
	add.n	a12, a2, a10
	add.n	a13, a12, a8
	l32i.n	a13, a13, 0
	beqi	a13, -1, .LBB17_1
	and	a13, a13, a11
	beqz	a13, .LBB17_1
	l32r	a13, .LCPI17_1
	add.n	a13, a12, a13
	l32i.n	a13, a13, 0
	bne	a13, a3, .LBB17_1
	l32r	a8, .LCPI17_4
	add.n	a8, a2, a8
	l32i.n	a10, a8, 0
	bnei	a10, 16, .LBB17_6
	j	.LBB17_10
.LBB17_6:
	l32r	a8, .LCPI17_3
	add.n	a8, a2, a8
	l32i.n	a8, a8, 0
	beqi	a8, -1, .LBB17_9
	l32r	a9, .LCPI17_5
	add.n	a9, a12, a9
	l32i.n	a12, a9, 0
	l32r	a9, .LCPI17_3
	add.n	a9, a2, a9
	addi.n	a13, a8, 1
	s32i.n	a13, a9, 0
	movi.n	a9, 15
	bltu	a9, a10, .LBB17_11
	movi.n	a9, 56
	mull	a9, a10, a9
	add.n	a9, a2, a9
	addmi	a13, a9, 4096
	movi.n	a10, 0
	s32i.n	a10, a13, 0
	l32r	a13, .LCPI17_8
	add.n	a13, a9, a13
	s8i	a10, a13, 0
	l32r	a13, .LCPI17_9
	add.n	a13, a9, a13
	s8i	a10, a13, 0
	l32r	a13, .LCPI17_10
	add.n	a13, a9, a13
	s32i.n	a12, a13, 0
	l32r	a12, .LCPI17_11
	add.n	a12, a9, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI17_12
	add.n	a12, a9, a12
	s32i.n	a3, a12, 0
	l32r	a12, .LCPI17_13
	add.n	a12, a9, a12
	s8i	a11, a12, 0
	l32r	a12, .LCPI17_14
	add.n	a12, a9, a12
	s32i.n	a10, a12, 0
	l32r	a12, .LCPI17_15
	add.n	a12, a9, a12
	s8i	a10, a12, 0
	l32r	a12, .LCPI17_16
	add.n	a12, a9, a12
	s16i	a10, a12, 0
	l32r	a12, .LCPI17_17
	add.n	a9, a9, a12
	s32i.n	a10, a9, 0
	l32r	a9, .LCPI17_4
	add.n	a9, a2, a9
	l32i.n	a10, a9, 0
	addi.n	a10, a10, 1
	s32i.n	a10, a9, 0
	mov.n	a9, a11
.LBB17_9:
	mov.n	a2, a9
	mov.n	a3, a8
	retw.n
.LBB17_10:
	mov.n	a2, a9
	mov.n	a3, a8
	retw.n
.LBB17_11:
	movi.n	a11, 16
	l32r	a12, .LCPI17_6
	l32r	a8, .LCPI17_7
	callx8	a8
.Lfunc_end17:
	.size	wanted_parent_done, .Lfunc_end17-wanted_parent_done

	.section	.text.wanted_parent_event_bytes,"ax",@progbits
	.global	wanted_parent_event_bytes
	.p2align	2
	.type	wanted_parent_event_bytes,@function
wanted_parent_event_bytes:
	entry	a1, 32
	movi.n	a2, 48
	retw.n
.Lfunc_end18:
	.size	wanted_parent_event_bytes, .Lfunc_end18-wanted_parent_event_bytes

	.literal_position
	.literal .LCPI19_0, 4096
	.literal .LCPI19_1, 16507
	.literal .LCPI19_2, 16043
	.literal .LCPI19_3, 15579
	.literal .LCPI19_4, 15115
	.literal .LCPI19_5, 14651
	.literal .LCPI19_6, 14187
	.literal .LCPI19_7, 13723
	.literal .LCPI19_8, 13259
	.literal .LCPI19_9, 12795
	.literal .LCPI19_10, 12331
	.literal .LCPI19_11, 11867
	.literal .LCPI19_12, 11403
	.literal .LCPI19_13, 10939
	.literal .LCPI19_14, 10475
	.literal .LCPI19_15, 10011
	.literal .LCPI19_16, 9547
	.literal .LCPI19_17, 4992
	.literal .LCPI19_18, 4940
	.literal .LCPI19_19, 4936
	.literal .LCPI19_20, 4884
	.literal .LCPI19_21, 4880
	.literal .LCPI19_22, 4828
	.literal .LCPI19_23, 4824
	.literal .LCPI19_24, 4772
	.literal .LCPI19_25, 4768
	.literal .LCPI19_26, 4716
	.literal .LCPI19_27, 4712
	.literal .LCPI19_28, 4660
	.literal .LCPI19_29, 4656
	.literal .LCPI19_30, 4604
	.literal .LCPI19_31, 4600
	.literal .LCPI19_32, 4548
	.literal .LCPI19_33, 4544
	.literal .LCPI19_34, 4492
	.literal .LCPI19_35, 4488
	.literal .LCPI19_36, 4436
	.literal .LCPI19_37, 4432
	.literal .LCPI19_38, 4380
	.literal .LCPI19_39, 4376
	.literal .LCPI19_40, 4324
	.literal .LCPI19_41, 4320
	.literal .LCPI19_42, 4268
	.literal .LCPI19_43, 4264
	.literal .LCPI19_44, 4212
	.literal .LCPI19_45, 4208
	.literal .LCPI19_46, 4156
	.literal .LCPI19_47, 4152
	.literal .LCPI19_48, 4100
	.literal .LCPI19_49, 16520
	.literal .LCPI19_50, 16516
	.literal .LCPI19_51, 16512
	.section	.text.wanted_parent_event_bytes,"ax",@progbits
	.section	.text.wanted_parent_init,"ax",@progbits
	.global	wanted_parent_init
	.p2align	2
	.type	wanted_parent_init,@function
wanted_parent_init:
	entry	a1, 32
	movi.n	a9, 0
	movi.n	a8, -1
.LBB19_1:
	add.n	a10, a2, a9
	s32i.n	a8, a10, 4
	s32i.n	a8, a10, 0
	addi	a9, a9, 32
	l32r	a10, .LCPI19_0
	bne	a9, a10, .LBB19_1
	l32r	a9, .LCPI19_1
	add.n	a10, a2, a9
	movi.n	a9, 2
	s8i	a9, a10, 0
	l32r	a10, .LCPI19_2
	add.n	a10, a2, a10
	s8i	a9, a10, 0
	l32r	a10, .LCPI19_3
	add.n	a10, a2, a10
	s8i	a9, a10, 0
	l32r	a10, .LCPI19_4
	add.n	a10, a2, a10
	s8i	a9, a10, 0
	l32r	a10, .LCPI19_5
	add.n	a10, a2, a10
	s8i	a9, a10, 0
	l32r	a10, .LCPI19_6
	add.n	a10, a2, a10
	s8i	a9, a10, 0
	l32r	a10, .LCPI19_7
	add.n	a10, a2, a10
	s8i	a9, a10, 0
	l32r	a10, .LCPI19_8
	add.n	a10, a2, a10
	s8i	a9, a10, 0
	l32r	a10, .LCPI19_9
	add.n	a10, a2, a10
	s8i	a9, a10, 0
	l32r	a10, .LCPI19_10
	add.n	a10, a2, a10
	s8i	a9, a10, 0
	l32r	a10, .LCPI19_11
	add.n	a10, a2, a10
	s8i	a9, a10, 0
	l32r	a10, .LCPI19_12
	add.n	a10, a2, a10
	s8i	a9, a10, 0
	l32r	a10, .LCPI19_13
	add.n	a10, a2, a10
	s8i	a9, a10, 0
	l32r	a10, .LCPI19_14
	add.n	a10, a2, a10
	s8i	a9, a10, 0
	l32r	a10, .LCPI19_15
	add.n	a10, a2, a10
	s8i	a9, a10, 0
	l32r	a10, .LCPI19_16
	add.n	a10, a2, a10
	s8i	a9, a10, 0
	l32r	a9, .LCPI19_17
	add.n	a9, a2, a9
	movi.n	a10, 0
.LBB19_3:
	add.n	a11, a9, a10
	s32i.n	a8, a11, 0
	addi	a10, a10, 16
	l32r	a11, .LCPI19_0
	bne	a10, a11, .LBB19_3
	l32r	a9, .LCPI19_18
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI19_19
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI19_20
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI19_21
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI19_22
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI19_23
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI19_24
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI19_25
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI19_26
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI19_27
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI19_28
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI19_29
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI19_30
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI19_31
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI19_32
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI19_33
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI19_34
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI19_35
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI19_36
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI19_37
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI19_38
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI19_39
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI19_40
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI19_41
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI19_42
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI19_43
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI19_44
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI19_45
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI19_46
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI19_47
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI19_48
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	addmi	a9, a2, 4096
	s32i.n	a8, a9, 0
	l32r	a8, .LCPI19_49
	add.n	a9, a2, a8
	movi.n	a8, 1
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI19_50
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI19_51
	add.n	a9, a2, a9
	movi.n	a10, 0
	s32i.n	a10, a9, 0
	mov.n	a2, a8
	retw.n
.Lfunc_end19:
	.size	wanted_parent_init, .Lfunc_end19-wanted_parent_init

	.literal_position
	.literal .LCPI20_0, 7048
	.section	.text.wanted_parent_init,"ax",@progbits
	.section	.text.wanted_parent_markers_bytes,"ax",@progbits
	.global	wanted_parent_markers_bytes
	.p2align	2
	.type	wanted_parent_markers_bytes,@function
wanted_parent_markers_bytes:
	entry	a1, 32
	l32r	a2, .LCPI20_0
	retw.n
.Lfunc_end20:
	.size	wanted_parent_markers_bytes, .Lfunc_end20-wanted_parent_markers_bytes

	.literal_position
	.literal .LCPI21_0, 6784
	.literal .LCPI21_1, memset
	.literal .LCPI21_2, 7040
	.section	.text.wanted_parent_markers_bytes,"ax",@progbits
	.section	.text.wanted_parent_markers_init,"ax",@progbits
	.global	wanted_parent_markers_init
	.p2align	2
	.type	wanted_parent_markers_init,@function
wanted_parent_markers_init:
	entry	a1, 32
	movi.n	a11, 0
	s32i	a11, a2, 248
	s32i	a11, a2, 240
	s32i	a11, a2, 232
	s32i	a11, a2, 224
	s32i	a11, a2, 216
	s32i	a11, a2, 208
	s32i	a11, a2, 200
	s32i	a11, a2, 192
	s32i	a11, a2, 184
	s32i	a11, a2, 176
	s32i	a11, a2, 168
	s32i	a11, a2, 160
	s32i	a11, a2, 152
	s32i	a11, a2, 144
	s32i	a11, a2, 136
	s32i	a11, a2, 128
	s32i	a11, a2, 120
	s32i	a11, a2, 112
	s32i	a11, a2, 104
	s32i	a11, a2, 96
	s32i	a11, a2, 88
	s32i	a11, a2, 80
	s32i	a11, a2, 72
	s32i	a11, a2, 64
	s32i.n	a11, a2, 56
	s32i.n	a11, a2, 48
	s32i.n	a11, a2, 40
	s32i.n	a11, a2, 32
	s32i.n	a11, a2, 24
	s32i.n	a11, a2, 16
	s32i.n	a11, a2, 8
	s32i.n	a11, a2, 0
	addmi	a10, a2, 256
	l32r	a12, .LCPI21_0
	l32r	a8, .LCPI21_1
	callx8	a8
	l32r	a8, .LCPI21_2
	add.n	a8, a2, a8
	movi.n	a9, 11
	s32i.n	a9, a8, 0
	retw.n
.Lfunc_end21:
	.size	wanted_parent_markers_init, .Lfunc_end21-wanted_parent_markers_init

	.literal_position
	.literal .LCPI22_0, 16512
	.literal .LCPI22_1, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.1
	.literal .LCPI22_2, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI22_3, 33928
	.literal .LCPI22_4, 9088
	.literal .LCPI22_5, 19976
	.literal .LCPI22_6, 24680
	.literal .LCPI22_7, 58472
	.literal .LCPI22_8, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.38
	.literal .LCPI22_9, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI22_10, memcpy
	.literal .LCPI22_11, .LJTI22_0
	.literal .LCPI22_12, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.56
	.literal .LCPI22_13, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI22_14, 33912
	.literal .LCPI22_15, 33926
	.literal .LCPI22_16, 24576
	.literal .LCPI22_17, 33925
	.literal .LCPI22_18, memcpy
	.literal .LCPI22_19, _RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12signal_childCsiYaEfNL9qCJ_29wanted_animation_starts_check
	.literal .LCPI22_20, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.57
	.literal .LCPI22_21, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI22_22, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.51
	.literal .LCPI22_23, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI22_24, memcpy
	.literal .LCPI22_25, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.55
	.literal .LCPI22_26, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI22_27, memcpy
	.literal .LCPI22_28, _RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12finish_entryCsiYaEfNL9qCJ_29wanted_animation_starts_check
	.literal .LCPI22_29, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.54
	.literal .LCPI22_30, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI22_31, memcpy
	.literal .LCPI22_32, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.53
	.literal .LCPI22_33, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI22_34, memcpy
	.literal .LCPI22_35, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.52
	.literal .LCPI22_36, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI22_37, memcpy
	.literal .LCPI22_38, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.47
	.literal .LCPI22_39, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI22_40, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.48
	.literal .LCPI22_41, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI22_42, memcpy
	.literal .LCPI22_43, 33924
	.literal .LCPI22_44, 33916
	.literal .LCPI22_45, 33900
	.literal .LCPI22_46, 33896
	.literal .LCPI22_47, _RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12signal_childCsiYaEfNL9qCJ_29wanted_animation_starts_check
	.literal .LCPI22_48, 24544
	.literal .LCPI22_49, 13824
	.literal .LCPI22_50, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.46
	.literal .LCPI22_51, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI22_52, memcpy
	.literal .LCPI22_53, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.49
	.literal .LCPI22_54, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI22_55, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.50
	.literal .LCPI22_56, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI22_57, memcpy
	.literal .LCPI22_58, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.44
	.literal .LCPI22_59, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI22_60, memcpy
	.literal .LCPI22_61, _RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12finish_entryCsiYaEfNL9qCJ_29wanted_animation_starts_check
	.literal .LCPI22_62, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.45
	.literal .LCPI22_63, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI22_64, memcpy
	.literal .LCPI22_65, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.42
	.literal .LCPI22_66, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI22_67, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.43
	.literal .LCPI22_68, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI22_69, 58476
	.literal .LCPI22_70, 33927
	.literal .LCPI22_71, 33920
	.literal .LCPI22_72, 65535
	.literal .LCPI22_73, 33908
	.literal .LCPI22_74, 33904
	.literal .LCPI22_75, memcpy
	.literal .LCPI22_76, 4096
	.literal .LCPI22_77, _RNvXs1_NtCsjJ35ykBksse_12wanted_round22animation_presentationINtNtB7_22presentation_instances9InstancesKj300_Kj40_Kj80_Kj10_ENtB5_13InstanceStore6retainCsiYaEfNL9qCJ_29wanted_animation_starts_check
	.literal .LCPI22_78, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.4
	.literal .LCPI22_79, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI22_80, memcpy
	.literal .LCPI22_81, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.41
	.literal .LCPI22_82, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI22_83, _RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12signal_childCsiYaEfNL9qCJ_29wanted_animation_starts_check
	.literal .LCPI22_84, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.58
	.literal .LCPI22_85, _RNvNtNtCsl0oeNk2RCTH_4core5slice5index16slice_index_fail
	.literal .LCPI22_86, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.39
	.literal .LCPI22_87, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI22_88, _RNvMs1_NtCsjJ35ykBksse_12wanted_round7win_keyINtB5_4KeysKj40_Kjc0_E7releaseCsiYaEfNL9qCJ_29wanted_animation_starts_check
	.literal .LCPI22_89, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.9
	.literal .LCPI22_90, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI22_91, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.7
	.literal .LCPI22_92, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI22_93, _RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12begin_signalCsiYaEfNL9qCJ_29wanted_animation_starts_check
	.literal .LCPI22_94, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.8
	.literal .LCPI22_95, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI22_96, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.6
	.literal .LCPI22_97, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI22_98, .LJTI22_1
	.literal .LCPI22_99, 7040
	.literal .LCPI22_100, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.23
	.literal .LCPI22_101, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI22_102, _RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12begin_signalCsiYaEfNL9qCJ_29wanted_animation_starts_check
	.literal .LCPI22_103, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.24
	.literal .LCPI22_104, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI22_105, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.22
	.literal .LCPI22_106, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI22_107, 4992
	.literal .LCPI22_108, 4996
	.literal .LCPI22_109, 5004
	.literal .LCPI22_110, _RINvMs3_NtCsjJ35ykBksse_12wanted_round16animation_startsINtB6_6StartsKj80_Kj100_E6finishKjc0_INtNtB8_22presentation_instances9InstancesKj300_Kj40_KB16_Kj10_EECsiYaEfNL9qCJ_29wanted_animation_starts_check
	.literal .LCPI22_111, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.21
	.literal .LCPI22_112, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI22_113, .LJTI22_2
	.literal .LCPI22_114, _RNvXs1_NtCsjJ35ykBksse_12wanted_round22animation_presentationINtNtB7_22presentation_instances9InstancesKj300_Kj40_Kj80_Kj10_ENtB5_13InstanceStore4viewCsiYaEfNL9qCJ_29wanted_animation_starts_check
	.literal .LCPI22_115, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.18
	.literal .LCPI22_116, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI22_117, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.19
	.literal .LCPI22_118, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI22_119, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.20
	.literal .LCPI22_120, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI22_121, _RINvMs3_NtCsjJ35ykBksse_12wanted_round16animation_startsINtB6_6StartsKj80_Kj100_E6finishKjc0_INtNtB8_22presentation_instances9InstancesKj300_Kj40_KB16_Kj10_EECsiYaEfNL9qCJ_29wanted_animation_starts_check
	.literal .LCPI22_122, _RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12begin_signalCsiYaEfNL9qCJ_29wanted_animation_starts_check
	.literal .LCPI22_123, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.17
	.literal .LCPI22_124, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI22_125, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.16
	.literal .LCPI22_126, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI22_127, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.14
	.literal .LCPI22_128, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI22_129, _RNvMs_NtCsjJ35ykBksse_12wanted_round18presentation_marksINtB4_5MarksKj300_E4pushCsiYaEfNL9qCJ_29wanted_animation_starts_check
	.literal .LCPI22_130, _RNvXs2_NtCsjJ35ykBksse_12wanted_round16animation_startsINtNtB7_22presentation_instances9InstancesKj300_Kj40_Kj80_Kj10_EINtB5_5OwnerKjc0_E12max_durationCsiYaEfNL9qCJ_29wanted_animation_starts_check
	.literal .LCPI22_131, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.15
	.literal .LCPI22_132, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI22_133, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.12
	.literal .LCPI22_134, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI22_135, _RNvXs1_NtCsjJ35ykBksse_12wanted_round22animation_presentationINtNtB7_22presentation_instances9InstancesKj300_Kj40_Kj80_Kj10_ENtB5_13InstanceStore4viewCsiYaEfNL9qCJ_29wanted_animation_starts_check
	.literal .LCPI22_136, memcpy
	.literal .LCPI22_137, __gedf2
	.literal .LCPI22_138, __unorddf2
	.literal .LCPI22_139, _RNvXs1_NtCsjJ35ykBksse_12wanted_round22animation_presentationINtNtB7_22presentation_instances9InstancesKj300_Kj40_Kj80_Kj10_ENtB5_13InstanceStore11set_metricsCsiYaEfNL9qCJ_29wanted_animation_starts_check
	.literal .LCPI22_140, _RNvXs1_NtCsjJ35ykBksse_12wanted_round22animation_presentationINtNtB7_22presentation_instances9InstancesKj300_Kj40_Kj80_Kj10_ENtB5_13InstanceStore4viewCsiYaEfNL9qCJ_29wanted_animation_starts_check
	.literal .LCPI22_141, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.13
	.literal .LCPI22_142, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI22_143, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.2
	.literal .LCPI22_144, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI22_145, 9547
	.literal .LCPI22_146, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.11
	.literal .LCPI22_147, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI22_148, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.10
	.literal .LCPI22_149, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI22_150, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.5
	.literal .LCPI22_151, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI22_152, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.40
	.literal .LCPI22_153, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI22_154, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.3
	.literal .LCPI22_155, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.section	.text.wanted_parent_markers_init,"ax",@progbits
	.section	.text.wanted_parent_next,"ax",@progbits
	.global	wanted_parent_next
	.p2align	2
	.type	wanted_parent_next,@function
wanted_parent_next:
	entry	a1, 800
	s32i	a6, a1, 100
	s32i	a2, a1, 104
	l32r	a8, .LCPI22_0
	add.n	a8, a3, a8
	l32i.n	a8, a8, 0
	bnez	a8, .LBB22_1
	j	.LBB22_317
.LBB22_1:
	addi.n	a2, a8, -1
	movi.n	a9, 16
	s32i	a9, a1, 88
	bgeu	a9, a8, .LBB22_2
	j	.LBB22_338
.LBB22_2:
	movi.n	a8, 56
	s32i	a8, a1, 96
	mull	a8, a2, a8
	addmi	a9, a3, 4096
	s32i	a9, a1, 92
	add.n	a8, a9, a8
	l32i.n	a9, a8, 4
	l32i.n	a10, a8, 0
	and	a9, a10, a9
	bnei	a9, -1, .LBB22_3
	j	.LBB22_317
.LBB22_3:
	l32i.n	a8, a8, 40
	beq	a8, a4, .LBB22_4
	j	.LBB22_317
.LBB22_4:
	l32r	a8, .LCPI22_3
	add.n	a8, a5, a8
	s32i.n	a8, a1, 56
	l32r	a8, .LCPI22_4
	add.n	a8, a3, a8
	s32i.n	a8, a1, 48
	l32r	a8, .LCPI22_5
	add.n	a8, a5, a8
	s32i.n	a8, a1, 60
	l32r	a8, .LCPI22_6
	add.n	a8, a5, a8
	s32i	a8, a1, 84
	addi	a8, a1, 120
	addi.n	a8, a8, 9
	s32i.n	a8, a1, 40
	movi	a8, 176
	add.n	a8, a1, a8
	addi	a8, a8, 0
	addi.n	a8, a8, 9
	s32i.n	a8, a1, 36
	movi	a8, 176
	add.n	a8, a1, a8
	addi	a8, a8, 0
	addi	a9, a8, 16
	s32i	a9, a1, 64
	addi.n	a8, a8, 8
	s32i	a8, a1, 76
.LBB22_5:
	l32i	a8, a1, 96
	mull	a8, a2, a8
	l32i	a9, a1, 92
	add.n	a12, a9, a8
	l32i.n	a4, a12, 4
	l32i.n	a8, a12, 0
	and	a9, a8, a4
	bnei	a9, -1, .LBB22_6
	j	.LBB22_266
.LBB22_6:
	l32i.n	a14, a12, 44
	l32i.n	a9, a12, 24
	movi.n	a10, 1
	s32i	a10, a1, 80
	and	a9, a9, a10
	bnez	a9, .LBB22_7
	j	.LBB22_141
.LBB22_7:
	s32i	a12, a1, 68
	l32r	a8, .LCPI22_7
	add.n	a8, a5, a8
	l32i.n	a4, a8, 0
	bnez	a4, .LBB22_8
	j	.LBB22_317
.LBB22_8:
	addi.n	a10, a4, -1
	l32i	a8, a1, 88
	bgeu	a8, a4, .LBB22_9
	j	.LBB22_343
.LBB22_9:
	movi	a12, 576
	mull	a8, a10, a12
	l32i	a9, a1, 84
	add.n	a8, a9, a8
	l32i.n	a9, a8, 4
	l32i.n	a11, a8, 0
	and	a9, a11, a9
	bnei	a9, -1, .LBB22_10
	j	.LBB22_317
.LBB22_10:
	l32i	a9, a1, 68
	l32i.n	a9, a9, 28
	l32i	a8, a8, 552
	beq	a8, a9, .LBB22_11
	j	.LBB22_317
.LBB22_11:
	s32i.n	a12, a1, 44
	s32i.n	a14, a1, 28
	s32i.n	a2, a1, 32
.LBB22_12:
	mull	a8, a10, a12
	l32i	a9, a1, 84
	add.n	a7, a9, a8
	l32i.n	a8, a7, 4
	l32i.n	a6, a7, 0
	and	a9, a6, a8
	bnei	a9, -1, .LBB22_13
	j	.LBB22_267
.LBB22_13:
	s32i	a6, a1, 176
	s32i	a8, a1, 180
	addi.n	a11, a7, 8
	movi	a12, 568
	l32r	a8, .LCPI22_10
	l32i	a10, a1, 76
	s32i.n	a12, a1, 52
	callx8	a8
	movi	a8, 536
	movi	a9, 176
	add.n	a9, a1, a9
	addi	a9, a9, 0
	add.n	a8, a9, a8
	l8ui	a8, a8, 0
	l32r	a9, .LCPI22_11
	addx4	a8, a8, a9
	l32i.n	a8, a8, 0
	movi	a2, 216
	s32i	a7, a1, 72
	jx	a8
.LBB22_14:
	movi	a8, 570
	movi	a9, 176
	add.n	a9, a1, a9
	addi	a9, a9, 0
	add.n	a10, a9, a8
	l8ui	a10, a10, 0
	beqz	a10, .LBB22_53
	beqi	a10, 1, .LBB22_358
	j	.LBB22_125
.LBB22_358:
	j	.LBB22_235
.LBB22_16:
	movi	a8, 570
	movi	a9, 176
	add.n	a9, a1, a9
	addi	a9, a9, 0
	add.n	a9, a9, a8
	l8ui	a9, a9, 0
	bnez	a9, .LBB22_125
	l32i	a9, a1, 704
	beqi	a9, 1, .LBB22_18
	j	.LBB22_324
.LBB22_18:
	l32i	a4, a1, 708
	movi.n	a9, 0
	j	.LBB22_20
.LBB22_19:
	addi	a9, a9, 32
	l32r	a10, .LCPI22_16
	bne	a9, a10, .LBB22_20
	j	.LBB22_317
.LBB22_20:
	add.n	a10, a5, a9
	l32r	a11, .LCPI22_15
	add.n	a11, a10, a11
	l8ui	a11, a11, 0
	beqi	a11, 2, .LBB22_19
	l32r	a11, .LCPI22_14
	add.n	a11, a10, a11
	l32i.n	a11, a11, 0
	bne	a11, a4, .LBB22_19
	l32r	a9, .LCPI22_15
	add.n	a9, a10, a9
	l8ui	a9, a9, 0
	bnei	a9, 2, .LBB22_23
	j	.LBB22_327
.LBB22_23:
	l32r	a9, .LCPI22_17
	add.n	a9, a10, a9
	l8ui	a10, a9, 0
	movi	a11, 191
	and	a10, a10, a11
	s8i	a10, a9, 0
	movi	a9, 176
	add.n	a9, a1, a9
	addi	a6, a9, 0
	add.n	a8, a6, a8
	movi.n	a7, 1
	s8i	a7, a8, 0
	movi	a12, 576
	l32r	a8, .LCPI22_18
	l32i	a10, a1, 72
	mov.n	a11, a6
	callx8	a8
	movi	a8, 569
	add.n	a8, a6, a8
	l8ui	a8, a8, 0
	movi	a9, 147
	bltu	a8, a9, .LBB22_24
	j	.LBB22_317
.LBB22_24:
	_slli	a8, a8, 5
	l32i.n	a9, a1, 60
	add.n	a8, a9, a8
	l32i.n	a9, a8, 4
	l32i.n	a10, a8, 0
	and	a9, a10, a9
	bnei	a9, -1, .LBB22_25
	j	.LBB22_317
.LBB22_25:
	l8ui	a8, a8, 17
	and	a8, a8, a7
	bnez	a8, .LBB22_138
	l32i	a11, a1, 728
	l32r	a8, .LCPI22_19
	mov.n	a10, a5
	mov.n	a12, a4
	j	.LBB22_63
.LBB22_27:
	movi	a8, 570
	movi	a9, 176
	add.n	a9, a1, a9
	addi	a9, a9, 0
	add.n	a9, a9, a8
	l8ui	a9, a9, 0
	beqz	a9, .LBB22_81
	beqi	a9, 1, .LBB22_29
	j	.LBB22_110
.LBB22_29:
	l32i	a10, a1, 740
	l32i	a9, a1, 736
	bltu	a10, a9, .LBB22_30
	j	.LBB22_251
.LBB22_30:
	movi.n	a8, 31
	bgeu	a8, a10, .LBB22_31
	j	.LBB22_348
.LBB22_31:
	mov.n	a13, a7
	_slli	a8, a10, 4
	l32i	a9, a1, 64
	add.n	a8, a9, a8
	l32i.n	a9, a8, 0
	movi.n	a11, 1
	and	a9, a9, a11
	bnez	a9, .LBB22_32
	j	.LBB22_326
.LBB22_32:
	l32i.n	a7, a8, 12
	l32i.n	a6, a8, 8
	addi.n	a8, a10, 1
	s32i	a8, a1, 740
	movi	a8, 176
	add.n	a8, a1, a8
	addi	a4, a8, 0
	movi	a12, 576
	l32r	a8, .LCPI22_42
	mov.n	a10, a13
	mov.n	a11, a4
	callx8	a8
	movi	a8, 569
	add.n	a8, a4, a8
	l8ui	a8, a8, 0
	movi.n	a9, 0
	l32i	a10, a1, 732
	j	.LBB22_34
.LBB22_33:
	addi	a9, a9, 32
	l32r	a11, .LCPI22_16
	bne	a9, a11, .LBB22_34
	j	.LBB22_138
.LBB22_34:
	add.n	a11, a5, a9
	l32r	a12, .LCPI22_15
	add.n	a12, a11, a12
	l8ui	a12, a12, 0
	beqi	a12, 2, .LBB22_33
	movi	a4, 255
	and	a12, a8, a4
	l32r	a13, .LCPI22_43
	add.n	a13, a11, a13
	l8ui	a13, a13, 0
	bne	a13, a12, .LBB22_33
	l32r	a12, .LCPI22_44
	add.n	a12, a11, a12
	l32i.n	a12, a12, 0
	bne	a12, a10, .LBB22_33
	l32r	a12, .LCPI22_45
	add.n	a12, a11, a12
	l32i.n	a12, a12, 0
	xor	a12, a12, a7
	l32r	a13, .LCPI22_46
	add.n	a13, a11, a13
	l32i.n	a13, a13, 0
	xor	a13, a13, a6
	or	a12, a13, a12
	bnez	a12, .LBB22_33
	l32r	a8, .LCPI22_14
	add.n	a8, a11, a8
	l32i.n	a12, a8, 0
	l32i	a11, a1, 728
	l32r	a8, .LCPI22_47
	mov.n	a10, a5
	callx8	a8
	and	a8, a10, a4
	bne	a8, a4, .LBB22_359
	j	.LBB22_138
.LBB22_359:
	j	.LBB22_317
.LBB22_39:
	movi	a8, 176
	add.n	a8, a1, a8
	addi	a8, a8, 0
	l32i	a9, a1, 704
	beqi	a9, 1, .LBB22_40
	j	.LBB22_311
.LBB22_40:
	movi	a9, 537
	add.n	a8, a8, a9
	l8ui	a8, a8, 0
	l32i	a11, a1, 708
	movi.n	a9, 0
	j	.LBB22_42
.LBB22_41:
	addi	a9, a9, 32
	l32r	a10, .LCPI22_16
	bne	a9, a10, .LBB22_42
	j	.LBB22_317
.LBB22_42:
	add.n	a7, a5, a9
	l32r	a10, .LCPI22_15
	add.n	a10, a7, a10
	l8ui	a10, a10, 0
	beqi	a10, 2, .LBB22_41
	l32r	a10, .LCPI22_14
	add.n	a10, a7, a10
	l32i.n	a10, a10, 0
	bne	a10, a11, .LBB22_41
	bnei	a8, 2, .LBB22_45
	j	.LBB22_116
.LBB22_45:
	beqi	a8, 1, .LBB22_46
	j	.LBB22_119
.LBB22_46:
	movi	a8, 570
	movi	a9, 176
	add.n	a9, a1, a9
	addi	a9, a9, 0
	add.n	a9, a9, a8
	l8ui	a9, a9, 0
	beqz	a9, .LBB22_122
	beqi	a9, 1, .LBB22_48
	j	.LBB22_125
.LBB22_48:
	mov.n	a6, a11
	movi	a9, 176
	add.n	a9, a1, a9
	addi	a11, a9, 0
	add.n	a8, a11, a8
	movi.n	a9, 2
	s8i	a9, a8, 0
	movi	a12, 576
	l32r	a8, .LCPI22_27
	l32i	a10, a1, 72
	callx8	a8
	l32r	a8, .LCPI22_15
	add.n	a8, a7, a8
	l8ui	a8, a8, 0
	bnei	a8, 2, .LBB22_49
	j	.LBB22_335
.LBB22_49:
	l32r	a8, .LCPI22_17
	add.n	a8, a7, a8
	l8ui	a8, a8, 0
	movi.n	a9, 32
	and	a9, a8, a9
	mov.n	a13, a6
	beqz	a9, .LBB22_138
	l32r	a9, .LCPI22_17
	add.n	a9, a7, a9
	movi	a10, 223
	and	a8, a8, a10
	s8i	a8, a9, 0
	l32i	a12, a1, 728
	movi	a8, 752
	add.n	a8, a1, a8
	addi	a10, a8, 0
	l32r	a8, .LCPI22_28
	mov.n	a11, a5
	callx8	a8
	movi	a8, 752
	add.n	a8, a1, a8
	l8ui	a9, a8, 0
	movi	a8, 254
	beq	a9, a8, .LBB22_360
	j	.LBB22_140
.LBB22_360:
	j	.LBB22_317
.LBB22_51:
	movi	a8, 570
	movi	a9, 176
	add.n	a9, a1, a9
	addi	a9, a9, 0
	add.n	a9, a9, a8
	l8ui	a9, a9, 0
	beqz	a9, .LBB22_64
	beqi	a9, 1, .LBB22_361
	j	.LBB22_125
.LBB22_361:
	j	.LBB22_245
.LBB22_53:
	movi	a9, 176
	add.n	a9, a1, a9
	addi	a4, a9, 0
	add.n	a8, a4, a8
	movi.n	a7, 1
	s8i	a7, a8, 0
	movi	a12, 576
	l32r	a8, .LCPI22_80
	l32i	a10, a1, 72
	mov.n	a11, a4
	callx8	a8
	movi	a8, 569
	add.n	a8, a4, a8
	l8ui	a8, a8, 0
	movi	a9, 147
	bltu	a8, a9, .LBB22_54
	j	.LBB22_317
.LBB22_54:
	_slli	a9, a8, 5
	l32i.n	a10, a1, 60
	add.n	a9, a10, a9
	l32i.n	a10, a9, 4
	l32i.n	a11, a9, 0
	and	a10, a11, a10
	bnei	a10, -1, .LBB22_55
	j	.LBB22_317
.LBB22_55:
	and	a10, a6, a7
	bnez	a10, .LBB22_56
	j	.LBB22_323
.LBB22_56:
	l32i.n	a9, a9, 24
	l32i	a10, a1, 188
	l32i	a11, a1, 184
	movi.n	a12, 0
	j	.LBB22_58
.LBB22_57:
	addi	a12, a12, 32
	l32r	a13, .LCPI22_16
	bne	a12, a13, .LBB22_58
	j	.LBB22_138
.LBB22_58:
	add.n	a13, a5, a12
	l32r	a14, .LCPI22_15
	add.n	a14, a13, a14
	l8ui	a14, a14, 0
	beqi	a14, 2, .LBB22_57
	l32r	a14, .LCPI22_43
	add.n	a14, a13, a14
	l8ui	a14, a14, 0
	bne	a14, a8, .LBB22_57
	l32r	a14, .LCPI22_44
	add.n	a14, a13, a14
	l32i.n	a14, a14, 0
	bne	a14, a9, .LBB22_57
	l32r	a14, .LCPI22_45
	add.n	a14, a13, a14
	l32i.n	a14, a14, 0
	xor	a14, a14, a10
	l32r	a15, .LCPI22_46
	add.n	a15, a13, a15
	l32i.n	a15, a15, 0
	xor	a15, a15, a11
	or	a14, a15, a14
	bnez	a14, .LBB22_57
	l32r	a8, .LCPI22_14
	add.n	a8, a13, a8
	l32i.n	a12, a8, 0
	l32i	a11, a1, 728
	l32r	a8, .LCPI22_83
	mov.n	a10, a5
.LBB22_63:
	callx8	a8
	movi	a8, 255
	and	a9, a10, a8
	bne	a9, a8, .LBB22_362
	j	.LBB22_138
.LBB22_362:
	j	.LBB22_317
.LBB22_64:
	movi	a9, 569
	movi	a10, 176
	add.n	a10, a1, a10
	addi	a10, a10, 0
	add.n	a9, a10, a9
	l8ui	a9, a9, 0
	movi	a10, 147
	bltu	a9, a10, .LBB22_65
	j	.LBB22_317
.LBB22_65:
	_slli	a10, a9, 5
	l32i.n	a11, a1, 60
	add.n	a11, a11, a10
	l32i.n	a10, a11, 4
	l32i.n	a12, a11, 0
	and	a10, a12, a10
	bnei	a10, -1, .LBB22_66
	j	.LBB22_317
.LBB22_66:
	movi.n	a10, 1
	and	a12, a6, a10
	bnez	a12, .LBB22_67
	j	.LBB22_322
.LBB22_67:
	l32i.n	a11, a11, 24
	l32i	a12, a1, 188
	l32i	a13, a1, 184
	movi.n	a14, 0
	j	.LBB22_69
.LBB22_68:
	addi	a14, a14, 32
	l32r	a15, .LCPI22_16
	bne	a14, a15, .LBB22_69
	j	.LBB22_80
.LBB22_69:
	add.n	a15, a5, a14
	l32r	a7, .LCPI22_15
	add.n	a7, a15, a7
	l8ui	a7, a7, 0
	beqi	a7, 2, .LBB22_68
	l32r	a7, .LCPI22_43
	add.n	a7, a15, a7
	l8ui	a7, a7, 0
	bne	a7, a9, .LBB22_68
	l32r	a7, .LCPI22_44
	add.n	a7, a15, a7
	l32i.n	a7, a7, 0
	bne	a7, a11, .LBB22_68
	l32r	a7, .LCPI22_45
	add.n	a7, a15, a7
	l32i.n	a7, a7, 0
	xor	a7, a7, a12
	l32r	a6, .LCPI22_46
	add.n	a6, a15, a6
	l32i.n	a6, a6, 0
	xor	a6, a6, a13
	or	a7, a6, a7
	bnez	a7, .LBB22_68
	l32r	a9, .LCPI22_14
	add.n	a9, a15, a9
	l32i.n	a4, a9, 0
	movi	a9, 176
	add.n	a9, a1, a9
	addi	a11, a9, 0
	add.n	a8, a11, a8
	s8i	a10, a8, 0
	s32i	a4, a1, 708
	s32i	a10, a1, 704
	movi	a12, 576
	l32r	a8, .LCPI22_60
	l32i	a10, a1, 72
	callx8	a8
	movi.n	a9, 0
	j	.LBB22_75
.LBB22_74:
	addi	a9, a9, 32
	l32r	a8, .LCPI22_16
	bne	a9, a8, .LBB22_75
	j	.LBB22_317
.LBB22_75:
	add.n	a8, a5, a9
	l32r	a10, .LCPI22_15
	add.n	a10, a8, a10
	l8ui	a10, a10, 0
	beqi	a10, 2, .LBB22_74
	l32r	a10, .LCPI22_14
	add.n	a10, a8, a10
	l32i.n	a10, a10, 0
	bne	a10, a4, .LBB22_74
	l32r	a9, .LCPI22_15
	add.n	a9, a8, a9
	l8ui	a9, a9, 0
	bnei	a9, 2, .LBB22_78
	j	.LBB22_339
.LBB22_78:
	l32r	a9, .LCPI22_44
	add.n	a9, a8, a9
	movi.n	a10, 0
	s32i.n	a10, a9, 0
	l32r	a9, .LCPI22_17
	add.n	a10, a8, a9
	l8ui	a11, a10, 0
	movi	a7, 254
	and	a9, a11, a7
	s8i	a9, a10, 0
	movi.n	a10, 4
	and	a10, a11, a10
	bnez	a10, .LBB22_139
	l32r	a10, .LCPI22_17
	add.n	a8, a8, a10
	movi.n	a10, 32
	or	a9, a9, a10
	s8i	a9, a8, 0
	j	.LBB22_138
.LBB22_80:
	movi	a9, 176
	add.n	a9, a1, a9
	addi	a11, a9, 0
	add.n	a8, a11, a8
	s8i	a10, a8, 0
	movi.n	a8, 0
	s32i	a8, a1, 704
	movi	a12, 576
	l32r	a8, .LCPI22_64
	j	.LBB22_115
.LBB22_81:
	movi	a9, 569
	movi	a10, 176
	add.n	a10, a1, a10
	addi	a10, a10, 0
	s32i.n	a9, a1, 52
	add.n	a10, a10, a9
	l8ui	a7, a10, 0
	movi	a10, 147
	bltu	a7, a10, .LBB22_82
	j	.LBB22_317
.LBB22_82:
	_slli	a10, a7, 5
	l32i.n	a9, a1, 60
	add.n	a10, a9, a10
	l32i.n	a11, a10, 4
	l32i.n	a12, a10, 0
	and	a11, a12, a11
	bnei	a11, -1, .LBB22_83
	j	.LBB22_317
.LBB22_83:
	l32i.n	a11, a10, 24
	s32i	a11, a1, 732
	movi.n	a12, 0
.LBB22_84:
	l32r	a4, .LCPI22_46
	l32r	a6, .LCPI22_48
	l32i.n	a10, a1, 56
	j	.LBB22_86
.LBB22_85:
	addi	a10, a10, 32
	addi	a6, a6, -32
	l32r	a13, .LCPI22_7
	bne	a4, a13, .LBB22_86
	j	.LBB22_114
.LBB22_86:
	add.n	a13, a5, a4
	l8ui	a14, a13, 30
	addi	a4, a4, 32
	beqi	a14, 2, .LBB22_85
	movi	a14, 255
	and	a14, a7, a14
	l8ui	a15, a13, 28
	bne	a15, a14, .LBB22_85
	l32i.n	a15, a13, 20
	bne	a15, a11, .LBB22_85
	l32i.n	a15, a13, 16
	bgeu	a12, a15, .LBB22_85
	l32r	a7, .LCPI22_7
	bne	a4, a7, .LBB22_92
	mov.n	a12, a15
	j	.LBB22_102
.LBB22_92:
	srli	a7, a6, 5
	j	.LBB22_95
.LBB22_93:
	minu	a15, a15, a6
.LBB22_94:
	addi	a10, a10, 32
	addi.n	a7, a7, -1
	beqz	a7, .LBB22_101
.LBB22_95:
	l8ui	a6, a10, 30
	beqi	a6, 2, .LBB22_94
	l8ui	a6, a10, 28
	bne	a6, a14, .LBB22_94
	l32i.n	a6, a10, 20
	bne	a6, a11, .LBB22_94
	l32i.n	a6, a10, 16
	bgeu	a12, a6, .LBB22_94
	bgeu	a6, a15, .LBB22_93
	mov.n	a13, a10
	j	.LBB22_93
.LBB22_101:
	l32i.n	a12, a13, 16
.LBB22_102:
	l32i	a10, a1, 736
	bnei	a10, 32, .LBB22_103
	j	.LBB22_317
.LBB22_103:
	l32i.n	a14, a13, 4
	l32i.n	a13, a13, 0
	movi.n	a7, 0
	j	.LBB22_105
.LBB22_104:
	add.n	a7, a7, a2
	l32r	a9, .LCPI22_49
	bne	a7, a9, .LBB22_105
	j	.LBB22_317
.LBB22_105:
	add.n	a6, a5, a7
	l32i.n	a4, a6, 0
	movi.n	a15, 1
	and	a4, a4, a15
	beqz	a4, .LBB22_104
	l32i.n	a4, a6, 12
	xor	a4, a4, a14
	l32i.n	a9, a6, 8
	xor	a9, a9, a13
	or	a9, a9, a4
	bnez	a9, .LBB22_104
	l32i	a7, a6, 212
	bnei	a7, -1, .LBB22_108
	j	.LBB22_317
.LBB22_108:
	addi.n	a9, a7, 1
	s32i	a9, a6, 212
	movi.n	a9, 31
	bgeu	a9, a10, .LBB22_109
	j	.LBB22_352
.LBB22_109:
	_slli	a9, a10, 4
	l32i	a10, a1, 64
	add.n	a9, a10, a9
	s32i.n	a13, a9, 8
	s32i.n	a15, a9, 0
	s32i.n	a14, a9, 12
	movi.n	a10, 0
	s32i.n	a10, a9, 4
	l32i	a9, a1, 736
	addi.n	a9, a9, 1
	s32i	a9, a1, 736
	movi	a9, 176
	add.n	a9, a1, a9
	addi	a9, a9, 0
	l32i.n	a10, a1, 52
	add.n	a9, a9, a10
	l8ui	a7, a9, 0
	j	.LBB22_84
.LBB22_110:
	movi	a8, 569
	movi	a9, 176
	add.n	a9, a1, a9
	addi	a9, a9, 0
	add.n	a8, a9, a8
	l8ui	a10, a8, 0
	movi	a8, 147
	bltu	a10, a8, .LBB22_111
	j	.LBB22_347
.LBB22_111:
	_slli	a8, a10, 5
	l32i.n	a9, a1, 60
	add.n	a8, a9, a8
	l32i.n	a9, a8, 4
	l32i.n	a10, a8, 0
	and	a9, a10, a9
	bnei	a9, -1, .LBB22_112
	j	.LBB22_325
.LBB22_112:
	l32i.n	a9, a8, 24
	bnei	a9, -1, .LBB22_113
	j	.LBB22_317
.LBB22_113:
	addi.n	a9, a9, 1
	s32i.n	a9, a8, 24
	j	.LBB22_125
.LBB22_114:
	movi	a9, 176
	add.n	a9, a1, a9
	addi	a11, a9, 0
	add.n	a8, a11, a8
	movi.n	a9, 1
	s8i	a9, a8, 0
	movi	a12, 576
	l32r	a8, .LCPI22_52
.LBB22_115:
	l32i	a10, a1, 72
	callx8	a8
	j	.LBB22_138
.LBB22_116:
	movi	a8, 570
	movi	a9, 176
	add.n	a9, a1, a9
	addi	a9, a9, 0
	add.n	a9, a9, a8
	l8ui	a9, a9, 0
	bnez	a9, .LBB22_125
	s32i.n	a11, a1, 24
	movi	a9, 176
	add.n	a9, a1, a9
	addi	a11, a9, 0
	add.n	a8, a11, a8
	movi.n	a9, 1
	s8i	a9, a8, 0
	movi	a12, 576
	l32r	a8, .LCPI22_24
	l32i	a10, a1, 72
	callx8	a8
	l32r	a8, .LCPI22_15
	add.n	a8, a7, a8
	l8ui	a8, a8, 0
	bnei	a8, 2, .LBB22_118
	j	.LBB22_334
.LBB22_118:
	l32r	a8, .LCPI22_17
	add.n	a8, a7, a8
	l8ui	a8, a8, 0
	movi.n	a9, 8
	and	a10, a8, a9
	bnez	a10, .LBB22_138
	j	.LBB22_277
.LBB22_119:
	movi	a8, 570
	movi	a9, 176
	add.n	a9, a1, a9
	addi	a9, a9, 0
	add.n	a9, a9, a8
	l8ui	a9, a9, 0
	bnez	a9, .LBB22_125
	s32i.n	a11, a1, 24
	movi	a9, 176
	add.n	a9, a1, a9
	addi	a11, a9, 0
	add.n	a8, a11, a8
	movi.n	a9, 1
	s8i	a9, a8, 0
	movi	a12, 576
	l32r	a8, .LCPI22_34
	l32i	a10, a1, 72
	callx8	a8
	l32r	a8, .LCPI22_15
	add.n	a8, a7, a8
	l8ui	a8, a8, 0
	bnei	a8, 2, .LBB22_121
	j	.LBB22_333
.LBB22_121:
	l32r	a8, .LCPI22_17
	add.n	a8, a7, a8
	l8ui	a8, a8, 0
	movi.n	a9, 3
	and	a9, a8, a9
	beqi	a9, 1, .LBB22_363
	j	.LBB22_138
.LBB22_363:
	j	.LBB22_276
.LBB22_122:
	s32i.n	a11, a1, 24
	movi	a9, 176
	add.n	a9, a1, a9
	addi	a11, a9, 0
	add.n	a8, a11, a8
	movi.n	a9, 1
	s32i.n	a9, a1, 16
	s8i	a9, a8, 0
	movi	a12, 576
	l32r	a8, .LCPI22_31
	l32i	a10, a1, 72
	callx8	a8
	l32r	a8, .LCPI22_15
	add.n	a8, a7, a8
	l8ui	a8, a8, 0
	bnei	a8, 2, .LBB22_123
	j	.LBB22_336
.LBB22_123:
	l32r	a8, .LCPI22_17
	add.n	a8, a7, a8
	l8ui	a8, a8, 0
	movi.n	a9, 4
	and	a10, a8, a9
	bnez	a10, .LBB22_124
	j	.LBB22_279
.LBB22_124:
	l32r	a8, .LCPI22_7
	add.n	a8, a5, a8
	l32i.n	a4, a8, 0
.LBB22_125:
	movi.n	a8, -1
	l32i	a11, a1, 72
	s32i.n	a8, a11, 0
	l32r	a9, .LCPI22_7
	add.n	a9, a5, a9
	addi.n	a10, a4, -1
	s32i.n	a10, a9, 0
	s32i.n	a8, a11, 4
	l32i	a11, a1, 736
	movi.n	a8, 33
	bltu	a11, a8, .LBB22_126
	j	.LBB22_268
.LBB22_126:
	_slli	a8, a11, 4
	l32i	a9, a1, 64
	add.n	a8, a9, a8
.LBB22_127:
	mov.n	a11, a9
	beq	a11, a8, .LBB22_137
	l32i.n	a9, a11, 0
	movi.n	a10, 1
	and	a12, a9, a10
	addi	a9, a11, 16
	beqz	a12, .LBB22_127
	l32i.n	a12, a11, 12
	l32i.n	a13, a11, 8
	movi.n	a14, 0
	j	.LBB22_131
.LBB22_130:
	add.n	a14, a14, a2
	l32r	a11, .LCPI22_49
	bne	a14, a11, .LBB22_131
	j	.LBB22_317
.LBB22_131:
	add.n	a11, a5, a14
	l32i.n	a15, a11, 0
	and	a15, a15, a10
	beqz	a15, .LBB22_130
	l32i.n	a15, a11, 12
	l32i.n	a7, a11, 8
	xor	a7, a7, a13
	xor	a15, a15, a12
	or	a15, a7, a15
	bnez	a15, .LBB22_130
	l32i.n	a12, a11, 0
	and	a10, a12, a10
	bnez	a10, .LBB22_134
	j	.LBB22_317
.LBB22_134:
	l32i	a10, a11, 212
	bnei	a10, 1, .LBB22_136
	movi.n	a10, 0
	s32i.n	a10, a11, 4
	s32i.n	a10, a11, 0
	j	.LBB22_127
.LBB22_136:
	addi.n	a10, a10, -1
	s32i	a10, a11, 212
	j	.LBB22_127
.LBB22_137:
	movi	a8, 176
	add.n	a8, a1, a8
	addi	a8, a8, 0
	l32i.n	a9, a1, 52
	add.n	a8, a8, a9
	l8ui	a8, a8, 0
	bnei	a8, 1, .LBB22_138
	j	.LBB22_220
.LBB22_138:
	l32r	a8, .LCPI22_7
	add.n	a8, a5, a8
	l32i.n	a4, a8, 0
	addi.n	a10, a4, -1
	l32i.n	a12, a1, 44
	bgeui	a10, 16, .LBB22_364
	j	.LBB22_12
.LBB22_364:
	j	.LBB22_345
.LBB22_139:
	l32i	a12, a1, 728
	movi	a8, 752
	add.n	a8, a1, a8
	addi	a10, a8, 0
	l32r	a8, .LCPI22_61
	mov.n	a11, a5
	mov.n	a13, a4
	callx8	a8
	movi	a8, 752
	add.n	a8, a1, a8
	l8ui	a9, a8, 0
	bne	a9, a7, .LBB22_140
	j	.LBB22_317
.LBB22_140:
	movi	a8, 255
	beq	a9, a8, .LBB22_138
	j	.LBB22_286
.LBB22_141:
	l32i.n	a13, a12, 12
	l32i.n	a7, a12, 8
	l8ui	a6, a12, 48
	l8ui	a9, a12, 50
	movi.n	a10, 20
	bne	a9, a10, .LBB22_142
	j	.LBB22_224
.LBB22_142:
	l8ui	a10, a12, 32
	movi.n	a11, 21
	bne	a9, a11, .LBB22_150
	mov.n	a13, a12
	movi.n	a8, 0
	j	.LBB22_145
.LBB22_144:
	addi	a8, a8, 32
	l32r	a9, .LCPI22_76
	bne	a8, a9, .LBB22_145
	j	.LBB22_317
.LBB22_145:
	add.n	a9, a3, a8
	l32i.n	a11, a9, 4
	l32i.n	a12, a9, 0
	and	a11, a12, a11
	beqi	a11, -1, .LBB22_144
	l32i.n	a11, a9, 24
	bne	a11, a14, .LBB22_144
	l32i.n	a8, a9, 4
	l32i.n	a11, a9, 0
	and	a8, a11, a8
	bnei	a8, -1, .LBB22_148
	j	.LBB22_319
.LBB22_148:
	l8ui	a8, a9, 30
	movi.n	a11, 4
	or	a8, a8, a11
	s8i	a8, a9, 30
	movi.n	a8, 0
	bne	a10, a8, .LBB22_149
	j	.LBB22_189
.LBB22_149:
	movi	a8, 99
	s8i	a8, a13, 50
	j	.LBB22_233
.LBB22_150:
	l32r	a11, .LCPI22_98
	addx4	a10, a10, a11
	l32i.n	a10, a10, 0
	s32i	a12, a1, 68
	jx	a10
.LBB22_151:
	l32i.n	a10, a12, 20
	s32i.n	a10, a1, 52
	l32i.n	a10, a12, 16
	s32i.n	a10, a1, 44
	l8ui	a10, a12, 49
	s32i	a10, a1, 72
	movi.n	a10, 0
	j	.LBB22_153
.LBB22_152:
	addi	a10, a10, 32
	l32r	a11, .LCPI22_76
	bne	a10, a11, .LBB22_153
	j	.LBB22_317
.LBB22_153:
	add.n	a15, a3, a10
	l32i.n	a11, a15, 4
	l32i.n	a12, a15, 0
	and	a11, a12, a11
	beqi	a11, -1, .LBB22_152
	l32i.n	a11, a15, 24
	bne	a11, a14, .LBB22_152
	l32i.n	a10, a15, 4
	l32i.n	a12, a15, 0
	and	a10, a12, a10
	bnei	a10, -1, .LBB22_156
	j	.LBB22_329
.LBB22_156:
	l32i.n	a10, a15, 16
	l32i	a11, a1, 80
	and	a10, a10, a11
	bnez	a10, .LBB22_157
	j	.LBB22_317
.LBB22_157:
	s32i.n	a12, a1, 12
	s32i.n	a6, a1, 8
	s32i.n	a7, a1, 16
	s32i.n	a14, a1, 28
	movi	a10, 464
	s32i.n	a2, a1, 32
	mull	a10, a2, a10
	l32i.n	a11, a1, 48
	add.n	a10, a11, a10
	movi	a11, 459
	add.n	a2, a10, a11
	l8ui	a11, a2, 0
	bnei	a11, 2, .LBB22_158
	j	.LBB22_330
.LBB22_158:
	movi.n	a14, 12
	bgeu	a14, a9, .LBB22_159
	j	.LBB22_250
.LBB22_159:
	l8ui	a12, a15, 28
	l32i.n	a7, a15, 20
	s32i.n	a7, a1, 24
	l32i	a6, a10, 404
	l32i	a7, a10, 400
	s32i.n	a10, a1, 20
	l32r	a10, .LCPI22_113
	addx4	a9, a9, a10
	l32i.n	a10, a1, 20
	l32i.n	a9, a9, 0
	jx	a9
.LBB22_160:
	movi	a8, 458
	add.n	a8, a10, a8
	l8ui	a8, a8, 0
	bnez	a8, .LBB22_203
	j	.LBB22_317
.LBB22_161:
	movi.n	a10, 0
	j	.LBB22_163
.LBB22_162:
	addi	a10, a10, 32
	l32r	a8, .LCPI22_76
	bne	a10, a8, .LBB22_163
	j	.LBB22_317
.LBB22_163:
	add.n	a8, a3, a10
	l32i.n	a11, a8, 4
	l32i.n	a12, a8, 0
	and	a11, a12, a11
	beqi	a11, -1, .LBB22_162
	l32i.n	a11, a8, 24
	bne	a11, a14, .LBB22_162
	s32i.n	a2, a1, 32
	l32i.n	a10, a8, 4
	l32i.n	a11, a8, 0
	and	a10, a11, a10
	bnei	a10, -1, .LBB22_166
	j	.LBB22_328
.LBB22_166:
	bnez	a9, .LBB22_250
	l8ui	a9, a8, 30
	l32i	a10, a1, 88
	and	a10, a9, a10
	beqz	a10, .LBB22_250
	l32i.n	a12, a8, 20
	l32i.n	a10, a8, 16
	movi	a11, 239
	and	a9, a9, a11
	s8i	a9, a8, 30
	l32i	a7, a1, 68
	l32i	a8, a1, 80
	s8i	a8, a7, 50
	and	a8, a10, a8
	bnez	a8, .LBB22_169
	j	.LBB22_331
.LBB22_169:
	movi	a8, 176
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi.n	a13, 0
	l32r	a8, .LCPI22_102
	mov.n	a11, a5
	callx8	a8
	l8ui	a8, a1, 176
	beqz	a8, .LBB22_170
	j	.LBB22_317
.LBB22_170:
	l32i.n	a8, a7, 4
	l32i.n	a9, a7, 0
	and	a8, a9, a8
	bnei	a8, -1, .LBB22_171
	j	.LBB22_332
.LBB22_171:
	l32i	a8, a1, 180
	s32i.n	a8, a7, 28
	l32i	a8, a1, 80
	s32i.n	a8, a7, 24
	j	.LBB22_233
.LBB22_172:
	s32i.n	a2, a1, 32
	bnez	a9, .LBB22_250
	l32i	a8, a1, 68
	l32i.n	a8, a8, 36
	movi.n	a9, 0
	j	.LBB22_175
.LBB22_174:
	addi	a9, a9, 16
	l32r	a10, .LCPI22_76
	bne	a9, a10, .LBB22_175
	j	.LBB22_317
.LBB22_175:
	add.n	a10, a3, a9
	l32r	a11, .LCPI22_107
	add.n	a11, a10, a11
	l32i.n	a11, a11, 0
	beqi	a11, -1, .LBB22_174
	l32i	a12, a1, 80
	and	a11, a11, a12
	beqz	a11, .LBB22_174
	l32r	a11, .LCPI22_108
	add.n	a11, a10, a11
	l32i.n	a11, a11, 0
	bne	a11, a8, .LBB22_174
	l32r	a8, .LCPI22_109
	add.n	a8, a10, a8
	l8ui	a8, a8, 0
	bnez	a8, .LBB22_250
	l32r	a8, .LCPI22_109
	add.n	a8, a10, a8
	l32i	a9, a1, 80
	s8i	a9, a8, 0
	movi.n	a9, 0
	j	.LBB22_181
.LBB22_180:
	addi	a9, a9, 32
	l32r	a8, .LCPI22_76
	bne	a9, a8, .LBB22_181
	j	.LBB22_317
.LBB22_181:
	add.n	a8, a3, a9
	l32i.n	a10, a8, 4
	l32i.n	a11, a8, 0
	and	a10, a11, a10
	beqi	a10, -1, .LBB22_180
	l32i.n	a10, a8, 24
	bne	a10, a14, .LBB22_180
	l32i.n	a9, a8, 4
	l32i.n	a10, a8, 0
	and	a9, a10, a9
	bnei	a9, -1, .LBB22_184
	j	.LBB22_337
.LBB22_184:
	l8ui	a9, a8, 29
	bnez	a9, .LBB22_185
	j	.LBB22_317
.LBB22_185:
	addi.n	a9, a9, -1
	s8i	a9, a8, 29
	movi	a6, 255
	and	a9, a9, a6
	bnez	a9, .LBB22_250
	l8ui	a8, a8, 30
	l32i	a9, a1, 80
	and	a8, a8, a9
	beqz	a8, .LBB22_250
	l32r	a8, .LCPI22_110
	mov.n	a10, a3
	l32i.n	a11, a1, 32
.LBB22_188:
	mov.n	a12, a5
	callx8	a8
	and	a8, a10, a6
	bne	a8, a6, .LBB22_365
	j	.LBB22_233
.LBB22_365:
	j	.LBB22_317
.LBB22_189:
	movi.n	a8, 12
	s8i	a8, a13, 50
	j	.LBB22_233
.LBB22_190:
	bgeu	a6, a7, .LBB22_191
	j	.LBB22_305
.LBB22_191:
	l32i	a8, a1, 68
	s8i	a14, a8, 50
	j	.LBB22_233
.LBB22_192:
	l8ui	a8, a15, 29
	l8ui	a9, a15, 30
	mov.n	a11, a10
	l32i	a10, a1, 80
	or	a9, a9, a10
	s8i	a9, a15, 30
	movi.n	a9, 0
	s32i	a9, a11, 404
	movi.n	a9, 8
	l32i	a10, a1, 68
	s8i	a9, a10, 50
	movi	a6, 255
	and	a8, a8, a6
	l32i.n	a11, a1, 32
	bnez	a8, .LBB22_233
	l32r	a8, .LCPI22_121
	mov.n	a10, a3
	j	.LBB22_188
.LBB22_194:
	mov.n	a9, a10
	bne	a6, a7, .LBB22_205
	movi.n	a8, 6
	j	.LBB22_204
.LBB22_196:
	mov.n	a2, a12
	l32i.n	a12, a1, 24
	l32i.n	a9, a15, 12
	l32i.n	a8, a15, 8
	movi.n	a10, 7
	l32i	a11, a1, 68
	s8i	a10, a11, 50
	l32i	a10, a1, 80
	l32i.n	a11, a1, 12
	and	a10, a11, a10
	l32i.n	a11, a1, 28
	beqz	a10, .LBB22_233
	beqz	a7, .LBB22_198
	j	.LBB22_312
.LBB22_198:
	movi	a8, 176
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi.n	a13, 0
	l32r	a8, .LCPI22_122
	mov.n	a11, a5
	callx8	a8
	l8ui	a8, a1, 176
	l32i	a10, a1, 68
	bnei	a8, 1, .LBB22_199
	j	.LBB22_317
.LBB22_199:
	l32i.n	a8, a10, 4
	l32i.n	a9, a10, 0
	and	a8, a9, a8
	bnei	a8, -1, .LBB22_200
	j	.LBB22_341
.LBB22_200:
	l32i	a8, a1, 180
	s32i.n	a8, a10, 28
	movi.n	a8, 1
	s32i.n	a8, a10, 24
	j	.LBB22_233
.LBB22_201:
	movi.n	a8, 1
	and	a8, a11, a8
	bnez	a8, .LBB22_202
	j	.LBB22_317
.LBB22_202:
	addi.n	a8, a6, 1
	s32i	a8, a10, 404
	movi.n	a8, 0
	s8i	a8, a2, 0
.LBB22_203:
	movi.n	a8, 2
.LBB22_204:
	l32i	a9, a1, 68
	s8i	a8, a9, 50
	j	.LBB22_233
.LBB22_205:
	movi.n	a8, 24
	bgeu	a8, a6, .LBB22_206
	j	.LBB22_353
.LBB22_206:
	s32i.n	a8, a1, 12
	_slli	a8, a6, 4
	add.n	a8, a9, a8
	l32i.n	a9, a8, 12
	s32i.n	a9, a1, 20
	l32i.n	a9, a8, 8
	s32i.n	a9, a1, 32
	l32i.n	a2, a8, 4
	l32i.n	a6, a8, 0
	movi	a8, 176
	add.n	a8, a1, a8
	addi	a10, a8, 0
	l32r	a8, .LCPI22_135
	mov.n	a11, a5
	l32i.n	a12, a1, 24
	callx8	a8
	l32i	a4, a1, 180
	l32i	a7, a1, 176
	and	a8, a7, a4
	bnei	a8, -1, .LBB22_207
	j	.LBB22_317
.LBB22_207:
	l8ui	a8, a1, 184
	s32i	a8, a1, 80
	movi.n	a12, 47
	l32r	a8, .LCPI22_136
	l32i.n	a10, a1, 40
	l32i.n	a11, a1, 36
	callx8	a8
	s32i	a4, a1, 124
	s32i	a7, a1, 120
	l32i	a8, a1, 80
	s8i	a8, a1, 128
	l32r	a8, .LCPI22_137
	l32i	a4, a1, 168
	l32i	a13, a1, 172
	mov.n	a10, a6
	s32i	a2, a1, 80
	mov.n	a11, a2
	mov.n	a12, a4
	mov.n	a2, a13
	callx8	a8
	movi.n	a7, -1
	mov.n	a8, a4
	s32i.n	a10, a1, 52
	bge	a7, a10, .LBB22_209
	mov.n	a8, a6
.LBB22_209:
	s32i.n	a8, a1, 44
	l32r	a8, .LCPI22_138
	mov.n	a10, a4
	mov.n	a11, a2
	mov.n	a12, a4
	mov.n	a13, a11
	callx8	a8
	movi.n	a4, 0
	mov.n	a8, a6
	bne	a10, a4, .LBB22_211
	l32i.n	a8, a1, 44
.LBB22_211:
	s32i	a8, a1, 168
	l32i.n	a11, a1, 24
	l32i	a8, a1, 80
	l32i.n	a12, a1, 52
	bge	a7, a12, .LBB22_213
	mov.n	a2, a8
.LBB22_213:
	bne	a10, a4, .LBB22_215
	mov.n	a8, a2
.LBB22_215:
	s32i	a8, a1, 172
	addi	a12, a1, 120
	l32r	a8, .LCPI22_139
	mov.n	a10, a5
	callx8	a8
	movi	a8, 255
	and	a9, a10, a8
	beq	a9, a8, .LBB22_216
	j	.LBB22_317
.LBB22_216:
	l32i	a10, a1, 68
	l32i.n	a8, a10, 4
	l32i.n	a9, a10, 0
	and	a8, a9, a8
	bnei	a8, -1, .LBB22_217
	j	.LBB22_340
.LBB22_217:
	movi.n	a8, 3
	s8i	a8, a10, 50
	movi.n	a9, 1
	l32i.n	a8, a1, 8
	and	a8, a8, a9
	beqz	a8, .LBB22_233
	movi.n	a7, 9
	l32i	a8, a1, 72
	bne	a8, a7, .LBB22_219
	j	.LBB22_313
.LBB22_219:
	l32i	a8, a1, 72
	beqi	a8, 4, .LBB22_366
	j	.LBB22_233
.LBB22_366:
	j	.LBB22_313
.LBB22_220:
	movi.n	a8, 1
	and	a8, a6, a8
	beqz	a8, .LBB22_222
	l32i	a13, a1, 188
	l32i	a12, a1, 184
	l32r	a8, .LCPI22_88
	mov.n	a10, a5
	callx8	a8
	movi	a8, 255
	and	a9, a10, a8
	beq	a9, a8, .LBB22_222
	j	.LBB22_317
.LBB22_222:
	l32i	a12, a1, 68
	l32i.n	a4, a12, 4
	l32i.n	a8, a12, 0
	and	a9, a8, a4
	bnei	a9, -1, .LBB22_223
	j	.LBB22_342
.LBB22_223:
	movi.n	a9, 0
	s32i.n	a9, a12, 24
	l32i.n	a13, a12, 12
	l32i.n	a7, a12, 8
	l8ui	a6, a12, 48
	l32i.n	a14, a12, 44
	l32i.n	a2, a1, 32
	l8ui	a9, a12, 50
	movi.n	a10, 20
	beq	a9, a10, .LBB22_224
	j	.LBB22_142
.LBB22_224:
	movi.n	a9, 0
	j	.LBB22_226
.LBB22_225:
	addi	a9, a9, 32
	l32r	a8, .LCPI22_76
	bne	a9, a8, .LBB22_226
	j	.LBB22_317
.LBB22_226:
	add.n	a8, a3, a9
	l32i.n	a10, a8, 4
	l32i.n	a11, a8, 0
	and	a10, a11, a10
	beqi	a10, -1, .LBB22_225
	l32i.n	a10, a8, 24
	bne	a10, a14, .LBB22_225
	l32i.n	a9, a8, 4
	l32i.n	a10, a8, 0
	and	a9, a10, a9
	bnei	a9, -1, .LBB22_229
	j	.LBB22_318
.LBB22_229:
	l32i.n	a9, a8, 16
	movi.n	a10, 1
	and	a9, a9, a10
	mov.n	a6, a12
	beqz	a9, .LBB22_320
	l32i.n	a12, a8, 20
	movi.n	a8, 21
	s8i	a8, a6, 50
	movi	a8, 176
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi.n	a7, 1
	l32r	a8, .LCPI22_93
	mov.n	a11, a5
	mov.n	a13, a7
	callx8	a8
	l8ui	a8, a1, 176
	bnei	a8, 1, .LBB22_231
	j	.LBB22_317
.LBB22_231:
	l32i.n	a8, a6, 4
	l32i.n	a9, a6, 0
	and	a8, a9, a8
	bnei	a8, -1, .LBB22_232
	j	.LBB22_321
.LBB22_232:
	l32i	a8, a1, 180
	s32i.n	a8, a6, 28
	s32i.n	a7, a6, 24
.LBB22_233:
	l32r	a8, .LCPI22_0
	add.n	a8, a3, a8
	l32i.n	a8, a8, 0
	addi.n	a2, a8, -1
	bgeui	a2, 16, .LBB22_234
	j	.LBB22_5
.LBB22_234:
	movi.n	a11, 16
	l32r	a12, .LCPI22_143
	l32r	a8, .LCPI22_144
	mov.n	a10, a2
	callx8	a8
.LBB22_235:
	movi	a10, 538
	add.n	a10, a9, a10
	l8ui	a10, a10, 0
	s32i	a10, a1, 88
	movi	a10, 537
	add.n	a9, a9, a10
	l8ui	a9, a9, 0
	s32i	a9, a1, 92
	l32i	a9, a1, 724
	s32i	a9, a1, 96
	l32i	a9, a1, 720
	s32i	a9, a1, 100
	movi	a9, 569
	movi	a10, 176
	add.n	a10, a1, a10
	addi	a10, a10, 0
	add.n	a9, a10, a9
	l8ui	a13, a9, 0
	movi	a9, 147
	bltu	a13, a9, .LBB22_236
	j	.LBB22_317
.LBB22_236:
	_slli	a9, a13, 5
	l32i.n	a10, a1, 60
	add.n	a9, a10, a9
	l32i.n	a10, a9, 4
	l32i.n	a11, a9, 0
	and	a10, a11, a10
	bnei	a10, -1, .LBB22_237
	j	.LBB22_317
.LBB22_237:
	movi.n	a12, 1
	and	a10, a6, a12
	beqz	a10, .LBB22_344
	l32i.n	a6, a9, 24
	l32i	a14, a1, 188
	l32i	a11, a1, 184
	movi.n	a9, 0
	l32r	a7, .LCPI22_15
	j	.LBB22_240
.LBB22_239:
	addi	a9, a9, 32
	l32r	a10, .LCPI22_16
	bne	a9, a10, .LBB22_240
	j	.LBB22_257
.LBB22_240:
	add.n	a10, a5, a9
	add.n	a15, a10, a7
	l8ui	a15, a15, 0
	beqi	a15, 2, .LBB22_239
	l32r	a15, .LCPI22_43
	add.n	a15, a10, a15
	l8ui	a15, a15, 0
	bne	a15, a13, .LBB22_239
	l32r	a15, .LCPI22_44
	add.n	a15, a10, a15
	l32i.n	a15, a15, 0
	bne	a15, a6, .LBB22_239
	l32r	a15, .LCPI22_45
	add.n	a15, a10, a15
	l32i.n	a15, a15, 0
	xor	a15, a15, a14
	l32r	a4, .LCPI22_46
	add.n	a4, a10, a4
	l32i.n	a4, a4, 0
	xor	a4, a4, a11
	or	a15, a4, a15
	bnez	a15, .LBB22_239
	l32r	a9, .LCPI22_14
	add.n	a9, a10, a9
	l32i.n	a9, a9, 0
	s32i	a9, a1, 84
	movi.n	a10, 0
	l32r	a9, .LCPI22_14
	s32i	a9, a1, 80
	l32r	a15, .LCPI22_15
	l32i	a7, a1, 84
	j	.LBB22_253
.LBB22_245:
	movi	a9, 176
	add.n	a9, a1, a9
	addi	a11, a9, 0
	add.n	a8, a11, a8
	movi.n	a9, 2
	s8i	a9, a8, 0
	movi	a12, 576
	l32r	a8, .LCPI22_57
	l32i	a10, a1, 72
	callx8	a8
	movi.n	a4, 0
	movi.n	a8, 4
	s32i.n	a8, a1, 16
	l32i	a7, a1, 708
	l32i	a8, a1, 704
	s32i.n	a8, a1, 24
	j	.LBB22_282
.LBB22_246:
	l32r	a8, .LCPI22_99
	l32i	a9, a1, 100
	add.n	a8, a9, a8
	l32i.n	a8, a8, 0
	beqz	a8, .LBB22_317
	l32i	a8, a1, 68
	l8ui	a8, a8, 33
	movi.n	a9, 4
	bgeu	a9, a8, .LBB22_248
	j	.LBB22_317
.LBB22_248:
	s32i.n	a2, a1, 32
	_slli	a8, a8, 7
	l32i	a9, a1, 100
	add.n	a8, a9, a8
	addmi	a8, a8, 6400
	l32i.n	a9, a8, 0
	beqz	a9, .LBB22_250
	addi.n	a9, a9, -1
	s32i.n	a9, a8, 0
.LBB22_250:
	movi.n	a8, -1
	l32i	a9, a1, 68
	s32i.n	a8, a9, 4
	s32i.n	a8, a9, 0
	movi	a9, 464
	l32i.n	a10, a1, 32
	mull	a9, a10, a9
	add.n	a9, a3, a9
	l32r	a10, .LCPI22_145
	add.n	a9, a9, a10
	movi.n	a10, 2
	s8i	a10, a9, 0
	l32r	a9, .LCPI22_0
	add.n	a9, a3, a9
	l32i.n	a10, a9, 0
	addi.n	a10, a10, -1
	s32i.n	a10, a9, 0
	mov.n	a4, a8
	l32i	a13, a1, 104
	j	.LBB22_284
.LBB22_251:
	movi	a9, 176
	add.n	a9, a1, a9
	addi	a6, a9, 0
	add.n	a8, a6, a8
	movi.n	a9, 2
	s8i	a9, a8, 0
	movi	a12, 576
	l32r	a8, .LCPI22_37
	mov.n	a10, a7
	mov.n	a11, a6
	callx8	a8
	movi	a8, 569
	add.n	a8, a6, a8
	l8ui	a2, a8, 0
	movi.n	a8, 5
	s32i.n	a8, a1, 16
	j	.LBB22_281
.LBB22_252:
	addi	a10, a10, 32
	l32r	a9, .LCPI22_16
	bne	a10, a9, .LBB22_253
	j	.LBB22_317
.LBB22_253:
	add.n	a4, a5, a10
	add.n	a9, a4, a15
	l8ui	a9, a9, 0
	beqi	a9, 2, .LBB22_252
	l32i	a9, a1, 80
	add.n	a9, a4, a9
	l32i.n	a9, a9, 0
	bne	a9, a7, .LBB22_252
	l32r	a9, .LCPI22_15
	add.n	a9, a4, a9
	l8ui	a9, a9, 0
	bnei	a9, 2, .LBB22_256
	j	.LBB22_350
.LBB22_256:
	l32r	a9, .LCPI22_44
	add.n	a9, a4, a9
	movi.n	a10, 0
	s32i.n	a10, a9, 0
.LBB22_257:
	movi.n	a7, 0
	l32r	a9, .LCPI22_15
	j	.LBB22_259
.LBB22_258:
	addi	a7, a7, 32
	l32r	a10, .LCPI22_16
	beq	a7, a10, .LBB22_263
.LBB22_259:
	add.n	a10, a5, a7
	add.n	a15, a10, a9
	l8ui	a15, a15, 0
	beqi	a15, 2, .LBB22_258
	l32r	a15, .LCPI22_43
	add.n	a15, a10, a15
	l8ui	a15, a15, 0
	bne	a15, a13, .LBB22_258
	l32r	a15, .LCPI22_44
	add.n	a15, a10, a15
	l32i.n	a15, a15, 0
	bne	a15, a6, .LBB22_258
	l32r	a15, .LCPI22_45
	add.n	a15, a10, a15
	l32i.n	a15, a15, 0
	xor	a15, a15, a14
	l32r	a4, .LCPI22_46
	add.n	a10, a10, a4
	l32i.n	a10, a10, 0
	xor	a10, a10, a11
	or	a10, a10, a15
	bnez	a10, .LBB22_258
	j	.LBB22_317
.LBB22_263:
	movi.n	a9, 0
	l32r	a10, .LCPI22_15
.LBB22_264:
	add.n	a7, a5, a9
	add.n	a15, a7, a10
	l8ui	a15, a15, 0
	beqi	a15, 2, .LBB22_269
	addi	a9, a9, 32
	l32r	a15, .LCPI22_16
	bne	a9, a15, .LBB22_264
	j	.LBB22_317
.LBB22_266:
	l32r	a10, .LCPI22_154
	l32r	a8, .LCPI22_155
	callx8	a8
.LBB22_267:
	l32r	a10, .LCPI22_152
	l32r	a8, .LCPI22_153
	callx8	a8
.LBB22_268:
	movi.n	a10, 0
	movi.n	a12, 32
	l32r	a13, .LCPI22_84
	l32r	a8, .LCPI22_85
	callx8	a8
.LBB22_269:
	l32r	a9, .LCPI22_69
	add.n	a9, a5, a9
	l32i.n	a15, a9, 0
	bnei	a15, -1, .LBB22_270
	j	.LBB22_317
.LBB22_270:
	l32r	a9, .LCPI22_69
	add.n	a9, a5, a9
	addi.n	a10, a15, 1
	s32i.n	a10, a9, 0
	movi.n	a9, 0
	s32i.n	a15, a1, 24
	j	.LBB22_272
.LBB22_271:
	add.n	a9, a9, a2
	l32r	a10, .LCPI22_49
	bne	a9, a10, .LBB22_272
	j	.LBB22_317
.LBB22_272:
	add.n	a10, a5, a9
	l32i.n	a15, a10, 0
	and	a15, a15, a12
	beqz	a15, .LBB22_271
	l32i.n	a15, a10, 12
	xor	a15, a15, a14
	l32i.n	a4, a10, 8
	xor	a4, a4, a11
	or	a15, a4, a15
	bnez	a15, .LBB22_271
	l32i	a9, a10, 212
	l32i.n	a15, a1, 24
	bnei	a9, -1, .LBB22_275
	j	.LBB22_317
.LBB22_275:
	addi.n	a9, a9, 1
	s32i	a9, a10, 212
	l32r	a9, .LCPI22_70
	add.n	a9, a7, a9
	l32i	a10, a1, 88
	s8i	a10, a9, 0
	l32r	a9, .LCPI22_15
	add.n	a9, a7, a9
	l32i	a10, a1, 92
	s8i	a10, a9, 0
	l32r	a9, .LCPI22_17
	add.n	a9, a7, a9
	movi.n	a10, 17
	s8i	a10, a9, 0
	l32r	a9, .LCPI22_43
	add.n	a9, a7, a9
	s8i	a13, a9, 0
	l32r	a9, .LCPI22_71
	add.n	a9, a7, a9
	l32r	a10, .LCPI22_72
	s32i.n	a10, a9, 0
	l32r	a9, .LCPI22_44
	add.n	a9, a7, a9
	s32i.n	a6, a9, 0
	l32r	a9, .LCPI22_14
	add.n	a9, a7, a9
	s32i.n	a15, a9, 0
	l32r	a9, .LCPI22_73
	add.n	a9, a7, a9
	l32i	a10, a1, 96
	s32i.n	a10, a9, 0
	l32r	a9, .LCPI22_74
	add.n	a9, a7, a9
	l32i	a10, a1, 100
	s32i.n	a10, a9, 0
	l32r	a9, .LCPI22_45
	add.n	a9, a7, a9
	s32i.n	a14, a9, 0
	l32r	a9, .LCPI22_46
	add.n	a9, a7, a9
	s32i.n	a11, a9, 0
	movi	a9, 176
	add.n	a9, a1, a9
	addi	a11, a9, 0
	add.n	a8, a11, a8
	movi.n	a9, 2
	s8i	a9, a8, 0
	s32i	a12, a1, 704
	s32i	a15, a1, 708
	movi	a12, 576
	l32r	a8, .LCPI22_75
	l32i	a10, a1, 72
	callx8	a8
	j	.LBB22_287
.LBB22_276:
	movi.n	a9, 2
	or	a8, a8, a9
	l32r	a9, .LCPI22_17
	add.n	a9, a7, a9
	s8i	a8, a9, 0
	movi.n	a8, 0
	j	.LBB22_278
.LBB22_277:
	l32r	a10, .LCPI22_17
	add.n	a10, a7, a10
	movi	a11, 231
	and	a8, a8, a11
	or	a8, a8, a9
	s8i	a8, a10, 0
	movi.n	a8, 2
.LBB22_278:
	s32i.n	a8, a1, 16
	j	.LBB22_280
.LBB22_279:
	or	a8, a8, a9
	l32r	a9, .LCPI22_17
	add.n	a9, a7, a9
	s8i	a8, a9, 0
.LBB22_280:
.LBB22_281:
.LBB22_282:
	s32i	a7, a1, 112
	s32i	a4, a1, 116
	movi.n	a4, 0
	movi.n	a8, 3
	l32i	a13, a1, 104
	l32i	a3, a1, 96
.LBB22_283:
	mov.n	a5, a2
.LBB22_284:
	l32i	a2, a1, 116
	l32i	a6, a1, 112
.LBB22_285:
	l8ui	a11, a1, 110
	s8i	a11, a13, 39
	l8ui	a11, a1, 109
	s8i	a11, a13, 38
	l8ui	a11, a1, 108
	s8i	a11, a13, 37
	movi.n	a11, 8
	ssl	a11
	src	a11, a14, a9
	s32i.n	a11, a13, 28
	movi	a11, 255
	and	a12, a12, a11
	_slli	a9, a9, 8
	or	a9, a9, a12
	s32i.n	a9, a13, 24
	s32i.n	a2, a13, 20
	s32i.n	a6, a13, 16
	l32i.n	a9, a1, 24
	s32i.n	a9, a13, 12
	s32i.n	a4, a13, 4
	s32i.n	a8, a13, 0
	s32i.n	a15, a13, 44
	s32i.n	a7, a13, 40
	l32i	a8, a1, 100
	s8i	a8, a13, 36
	s32i.n	a10, a13, 32
	l32i.n	a8, a1, 16
	and	a8, a8, a11
	and	a9, a5, a11
	_slli	a9, a9, 8
	_slli	a10, a3, 16
	or	a9, a10, a9
	or	a8, a9, a8
	s32i.n	a8, a13, 8
	retw.n
.LBB22_286:
	s32i.n	a9, a1, 16
	l32i	a4, a1, 764
	l32i	a7, a1, 760
	l32i	a8, a1, 756
	s32i.n	a8, a1, 24
	movi	a8, 754
	add.n	a8, a1, a8
	l16ui	a8, a8, 0
	s32i	a8, a1, 96
	movi	a8, 753
	add.n	a8, a1, a8
	l8ui	a2, a8, 0
	l32i.n	a8, a1, 16
	beqi	a8, 3, .LBB22_287
	j	.LBB22_282
.LBB22_287:
	movi.n	a8, 0
	l32i.n	a12, a1, 28
	j	.LBB22_289
.LBB22_288:
	addi	a8, a8, 32
	l32r	a9, .LCPI22_76
	bne	a8, a9, .LBB22_289
	j	.LBB22_317
.LBB22_289:
	add.n	a9, a3, a8
	l32i.n	a10, a9, 4
	l32i.n	a11, a9, 0
	and	a10, a11, a10
	beqi	a10, -1, .LBB22_288
	l32i.n	a10, a9, 24
	bne	a10, a12, .LBB22_288
	l32i.n	a8, a9, 4
	l32i.n	a10, a9, 0
	and	a8, a10, a8
	bnei	a8, -1, .LBB22_292
	j	.LBB22_349
.LBB22_292:
	l32i.n	a11, a1, 24
	s32i.n	a11, a9, 20
	movi.n	a8, 1
	s32i.n	a8, a9, 16
	l32r	a8, .LCPI22_77
	mov.n	a10, a5
	callx8	a8
	movi	a8, 255
	and	a9, a10, a8
	beq	a9, a8, .LBB22_293
	j	.LBB22_317
.LBB22_293:
	movi.n	a8, 3
	s32i.n	a8, a1, 16
	j	.LBB22_282
.LBB22_294:
	mov.n	a7, a12
	movi.n	a8, 24
	mov.n	a10, a6
	bgeu	a8, a6, .LBB22_295
	j	.LBB22_354
.LBB22_295:
	_slli	a8, a10, 4
	l32i.n	a9, a1, 20
	add.n	a8, a9, a8
	l8ui	a9, a8, 10
	movi	a10, 205
	mull	a10, a9, a10
	srli	a10, a10, 10
	movi.n	a11, 5
	mull	a10, a10, a11
	sub	a12, a9, a10
	l16ui	a11, a8, 8
	l32r	a8, .LCPI22_129
	l32i	a10, a1, 100
	mov.n	a2, a12
	callx8	a8
	movi	a8, 255
	and	a9, a10, a8
	beq	a9, a8, .LBB22_296
	j	.LBB22_317
.LBB22_296:
	movi	a8, 176
	add.n	a8, a1, a8
	addi	a10, a8, 0
	l32r	a8, .LCPI22_130
	mov.n	a11, a5
	mov.n	a12, a7
	callx8	a8
	l8ui	a8, a1, 176
	bnei	a8, 1, .LBB22_297
	j	.LBB22_317
.LBB22_297:
	l32i	a9, a1, 68
	l32i.n	a8, a9, 4
	l32i.n	a9, a9, 0
	and	a8, a9, a8
	bnei	a8, -1, .LBB22_298
	j	.LBB22_351
.LBB22_298:
	l32i	a8, a1, 188
	l32i	a9, a1, 184
	movi.n	a10, 4
	l32i	a11, a1, 68
	s8i	a10, a11, 50
	s32i	a8, a1, 116
	s32i	a9, a1, 112
	movi.n	a4, 0
	movi.n	a8, 6
	s32i.n	a4, a1, 16
	l32i	a13, a1, 104
	mov.n	a12, a7
	j	.LBB22_283
.LBB22_299:
	l32i.n	a15, a1, 24
	movi.n	a9, 5
	l32i	a10, a1, 68
	s8i	a9, a10, 50
	movi.n	a9, 25
	mov.n	a10, a6
	bltu	a6, a9, .LBB22_300
	j	.LBB22_355
.LBB22_300:
	_slli	a9, a10, 4
	l32i.n	a10, a1, 20
	add.n	a9, a10, a9
	l8ui	a10, a9, 12
	s32i	a10, a1, 100
	l32i.n	a10, a9, 8
	l32i.n	a14, a9, 4
	l32i.n	a12, a9, 0
	l8ui	a11, a9, 15
	s8i	a11, a1, 110
	l8ui	a11, a9, 13
	l8ui	a9, a9, 14
	_slli	a9, a9, 8
	or	a9, a9, a11
	s16i	a9, a1, 108
	movi.n	a9, 24
	ssl	a9
	mov.n	a5, a12
	src	a9, a14, a12
	movi.n	a11, -2
	xor	a11, a8, a11
	movi.n	a12, -1
	xor	a12, a4, a12
	or	a11, a11, a12
	beqz	a11, .LBB22_317
	srli	a14, a14, 8
	l32i.n	a11, a1, 16
	extui	a3, a11, 16, 16
	srli	a11, a11, 8
	s32i.n	a13, a1, 24
	l32i	a13, a1, 104
	l32i.n	a7, a1, 28
	mov.n	a12, a5
	mov.n	a5, a11
	l32i.n	a2, a1, 52
	l32i.n	a6, a1, 44
	j	.LBB22_285
.LBB22_302:
	l8ui	a8, a15, 30
	movi.n	a9, 8
	or	a8, a8, a9
	s8i	a8, a15, 30
	movi.n	a8, 13
	l32i	a9, a1, 68
	s8i	a8, a9, 50
	movi	a8, 176
	add.n	a8, a1, a8
	addi	a10, a8, 0
	l32r	a8, .LCPI22_114
	mov.n	a11, a5
	l32i.n	a12, a1, 24
	callx8	a8
	l32i	a8, a1, 180
	l32i	a9, a1, 176
	and	a8, a9, a8
	bnei	a8, -1, .LBB22_303
	j	.LBB22_317
.LBB22_303:
	l32i.n	a8, a1, 24
	s32i	a8, a1, 116
	l32i.n	a8, a1, 28
	s32i	a8, a1, 112
	movi	a8, 258
	add.n	a8, a1, a8
	l8ui	a8, a8, 0
	l32i	a9, a1, 80
	and	a8, a8, a9
	s32i.n	a8, a1, 16
	movi.n	a3, 0
	movi.n	a8, 9
	mov.n	a5, a3
	mov.n	a4, a3
	l32i	a13, a1, 104
	j	.LBB22_284
.LBB22_304:
	movi.n	a8, 1
	l32i	a9, a1, 68
	s8i	a8, a9, 50
	l32i.n	a9, a1, 28
	extui	a3, a9, 16, 16
	srli	a5, a9, 8
	movi.n	a4, 0
	movi.n	a8, 4
	j	.LBB22_310
.LBB22_305:
	movi.n	a8, 24
	mov.n	a10, a6
	bgeu	a8, a6, .LBB22_306
	j	.LBB22_356
.LBB22_306:
	l32i.n	a8, a1, 20
	addx2	a8, a10, a8
	l16ui	a8, a8, 408
	bltui	a8, 256, .LBB22_307
	j	.LBB22_357
.LBB22_307:
	_slli	a8, a8, 4
	add.n	a9, a3, a8
	l32r	a8, .LCPI22_107
	add.n	a8, a9, a8
	l32i.n	a8, a8, 0
	bnei	a8, -1, .LBB22_308
	j	.LBB22_346
.LBB22_308:
	l32r	a11, .LCPI22_108
	add.n	a9, a9, a11
	l32i.n	a9, a9, 0
	s32i.n	a9, a1, 24
	addi.n	a9, a10, 1
	l32i.n	a10, a1, 20
	s32i	a9, a10, 404
	l32i	a9, a1, 80
	and	a8, a8, a9
	l32i.n	a9, a1, 28
	beqz	a8, .LBB22_317
	extui	a3, a9, 16, 16
	srli	a5, a9, 8
	movi.n	a4, 0
	movi.n	a8, 8
.LBB22_310:
	s32i.n	a9, a1, 16
	l32i	a13, a1, 104
	j	.LBB22_284
.LBB22_311:
	l32r	a10, .LCPI22_22
	l32r	a8, .LCPI22_23
	callx8	a8
.LBB22_312:
	l8ui	a10, a15, 30
	l32i	a12, a1, 88
	or	a10, a10, a12
	s8i	a10, a15, 30
	s32i	a9, a1, 116
	s32i	a8, a1, 112
	movi.n	a4, 0
	movi.n	a8, 6
	l32i	a9, a1, 80
	s32i.n	a9, a1, 16
	s32i.n	a11, a1, 24
	l32i	a13, a1, 104
	mov.n	a12, a2
	j	.LBB22_284
.LBB22_313:
	s32i	a9, a1, 100
	movi	a8, 176
	add.n	a8, a1, a8
	addi	a10, a8, 0
	l32r	a8, .LCPI22_140
	mov.n	a11, a5
	l32i.n	a12, a1, 24
	callx8	a8
	l32i	a8, a1, 180
	l32i	a9, a1, 176
	and	a8, a9, a8
	beqi	a8, -1, .LBB22_317
	s32i	a6, a1, 112
	l32i	a8, a1, 80
	s32i	a8, a1, 116
	l32i	a8, a1, 72
	beq	a8, a7, .LBB22_316
	s32i	a4, a1, 100
.LBB22_316:
	l32i	a10, a1, 240
	l32i	a9, a1, 244
	l32i	a8, a1, 88
	ssl	a8
	src	a3, a9, a10
	l32i.n	a8, a1, 12
	ssl	a8
	s32i.n	a9, a1, 24
	s32i.n	a10, a1, 16
	src	a5, a9, a10
	ssl	a8
	l32i.n	a12, a1, 32
	l32i.n	a8, a1, 20
	src	a9, a8, a12
	srli	a14, a8, 8
	movi.n	a8, 5
	l32i.n	a10, a1, 28
	l32i	a13, a1, 104
	j	.LBB22_284
.LBB22_317:
	movi.n	a8, -1
	l32i	a9, a1, 104
	s32i.n	a8, a9, 4
	s32i.n	a8, a9, 0
	retw.n
.LBB22_318:
	l32r	a10, .LCPI22_96
	l32r	a8, .LCPI22_97
	callx8	a8
.LBB22_319:
	l32r	a10, .LCPI22_89
	l32r	a8, .LCPI22_90
	callx8	a8
.LBB22_320:
	l32r	a10, .LCPI22_91
	l32r	a8, .LCPI22_92
	callx8	a8
.LBB22_321:
	l32r	a10, .LCPI22_94
	l32r	a8, .LCPI22_95
	callx8	a8
.LBB22_322:
	l32r	a10, .LCPI22_58
	l32r	a8, .LCPI22_59
	callx8	a8
.LBB22_323:
	l32r	a10, .LCPI22_81
	l32r	a8, .LCPI22_82
	callx8	a8
.LBB22_324:
	l32r	a10, .LCPI22_12
	l32r	a8, .LCPI22_13
	callx8	a8
.LBB22_325:
	l32r	a10, .LCPI22_55
	l32r	a8, .LCPI22_56
	callx8	a8
.LBB22_326:
	l32r	a10, .LCPI22_40
	l32r	a8, .LCPI22_41
	callx8	a8
.LBB22_327:
	l32r	a10, .LCPI22_20
	l32r	a8, .LCPI22_21
	callx8	a8
.LBB22_328:
	l32r	a10, .LCPI22_105
	l32r	a8, .LCPI22_106
	callx8	a8
.LBB22_329:
	l32r	a10, .LCPI22_148
	l32r	a8, .LCPI22_149
	callx8	a8
.LBB22_330:
	l32r	a10, .LCPI22_146
	l32r	a8, .LCPI22_147
	callx8	a8
.LBB22_331:
	l32r	a10, .LCPI22_100
	l32r	a8, .LCPI22_101
	callx8	a8
.LBB22_332:
	l32r	a10, .LCPI22_103
	l32r	a8, .LCPI22_104
	callx8	a8
.LBB22_333:
	l32r	a10, .LCPI22_35
	l32r	a8, .LCPI22_36
	callx8	a8
.LBB22_334:
	l32r	a10, .LCPI22_25
	l32r	a8, .LCPI22_26
	callx8	a8
.LBB22_335:
	l32r	a10, .LCPI22_29
	l32r	a8, .LCPI22_30
	callx8	a8
.LBB22_336:
	l32r	a10, .LCPI22_32
	l32r	a8, .LCPI22_33
	callx8	a8
.LBB22_337:
	l32r	a10, .LCPI22_111
	l32r	a8, .LCPI22_112
	callx8	a8
.LBB22_338:
	movi.n	a11, 16
	l32r	a12, .LCPI22_1
	l32r	a8, .LCPI22_2
	mov.n	a10, a2
	callx8	a8
.LBB22_339:
	l32r	a10, .LCPI22_62
	l32r	a8, .LCPI22_63
	callx8	a8
.LBB22_340:
	l32r	a10, .LCPI22_141
	l32r	a8, .LCPI22_142
	callx8	a8
.LBB22_341:
	l32r	a10, .LCPI22_123
	l32r	a8, .LCPI22_124
	callx8	a8
.LBB22_342:
	l32r	a10, .LCPI22_150
	l32r	a8, .LCPI22_151
	callx8	a8
.LBB22_343:
	movi.n	a11, 16
	l32r	a12, .LCPI22_8
	l32r	a8, .LCPI22_9
	callx8	a8
.LBB22_344:
	l32r	a10, .LCPI22_65
	l32r	a8, .LCPI22_66
	callx8	a8
.LBB22_345:
	movi.n	a11, 16
	l32r	a12, .LCPI22_86
	l32r	a8, .LCPI22_87
	callx8	a8
.LBB22_346:
	l32r	a10, .LCPI22_119
	l32r	a8, .LCPI22_120
	callx8	a8
.LBB22_347:
	movi	a11, 147
	l32r	a12, .LCPI22_53
	l32r	a8, .LCPI22_54
	callx8	a8
.LBB22_348:
	movi.n	a11, 32
	l32r	a12, .LCPI22_38
	l32r	a8, .LCPI22_39
	callx8	a8
.LBB22_349:
	l32r	a10, .LCPI22_78
	l32r	a8, .LCPI22_79
	callx8	a8
.LBB22_350:
	l32r	a10, .LCPI22_67
	l32r	a8, .LCPI22_68
	callx8	a8
.LBB22_351:
	l32r	a10, .LCPI22_131
	l32r	a8, .LCPI22_132
	callx8	a8
.LBB22_352:
	movi.n	a11, 32
	l32r	a12, .LCPI22_50
	l32r	a8, .LCPI22_51
	callx8	a8
.LBB22_353:
	movi.n	a11, 25
	l32r	a12, .LCPI22_133
	l32r	a8, .LCPI22_134
	mov.n	a10, a6
	callx8	a8
.LBB22_354:
	movi.n	a11, 25
	l32r	a12, .LCPI22_127
	l32r	a8, .LCPI22_128
	callx8	a8
.LBB22_355:
	movi.n	a11, 25
	l32r	a12, .LCPI22_125
	l32r	a8, .LCPI22_126
	callx8	a8
.LBB22_356:
	movi.n	a11, 25
	l32r	a12, .LCPI22_115
	l32r	a8, .LCPI22_116
	callx8	a8
.LBB22_357:
	movi	a11, 256
	l32r	a12, .LCPI22_117
	l32r	a9, .LCPI22_118
	mov.n	a10, a8
	callx8	a9
.Lfunc_end22:
	.size	wanted_parent_next, .Lfunc_end22-wanted_parent_next
	.section	.rodata.wanted_parent_next,"a",@progbits
	.p2align	2, 0x0
.LJTI22_0:
	.word	.LBB22_14
	.word	.LBB22_51
	.word	.LBB22_27
	.word	.LBB22_39
	.word	.LBB22_16
.LJTI22_1:
	.word	.LBB22_151
	.word	.LBB22_172
	.word	.LBB22_161
	.word	.LBB22_246
.LJTI22_2:
	.word	.LBB22_304
	.word	.LBB22_160
	.word	.LBB22_194
	.word	.LBB22_294
	.word	.LBB22_299
	.word	.LBB22_201
	.word	.LBB22_196
	.word	.LBB22_192
	.word	.LBB22_190
	.word	.LBB22_250
	.word	.LBB22_250
	.word	.LBB22_250
	.word	.LBB22_302

	.literal_position
	.literal .LCPI23_0, 16512
	.literal .LCPI23_1, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.1
	.literal .LCPI23_2, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI23_3, 4100
	.literal .LCPI23_4, 9088
	.literal .LCPI23_5, 9547
	.literal .LCPI23_6, 4992
	.literal .LCPI23_7, 4996
	.literal .LCPI23_8, 4096
	.literal .LCPI23_9, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.77
	.literal .LCPI23_10, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI23_11, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.78
	.literal .LCPI23_12, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI23_13, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.79
	.literal .LCPI23_14, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI23_15, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.76
	.literal .LCPI23_16, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.section	.rodata.wanted_parent_next,"a",@progbits
	.section	.text.wanted_parent_presented,"ax",@progbits
	.global	wanted_parent_presented
	.p2align	2
	.type	wanted_parent_presented,@function
wanted_parent_presented:
	entry	a1, 32
	mov.n	a8, a2
	l32r	a9, .LCPI23_0
	add.n	a9, a8, a9
	l32i.n	a9, a9, 0
	movi.n	a2, 0
	beqz	a9, .LBB23_17
	addi.n	a10, a9, -1
	movi.n	a11, 16
	bgeu	a11, a9, .LBB23_2
	j	.LBB23_20
.LBB23_2:
	movi.n	a9, 56
	mull	a9, a10, a9
	add.n	a9, a8, a9
	l32r	a11, .LCPI23_3
	add.n	a11, a9, a11
	l32i.n	a11, a11, 0
	addmi	a9, a9, 4096
	l32i.n	a12, a9, 0
	and	a11, a12, a11
	bnei	a11, -1, .LBB23_3
	j	.LBB23_17
.LBB23_3:
	l32i.n	a11, a9, 40
	beq	a11, a3, .LBB23_4
	j	.LBB23_17
.LBB23_4:
	l8ui	a11, a9, 50
	beqi	a11, 5, .LBB23_5
	j	.LBB23_17
.LBB23_5:
	l8ui	a9, a9, 32
	movi	a11, 255
	and	a9, a9, a11
	bnez	a9, .LBB23_17
	movi	a9, 464
	mull	a9, a10, a9
	add.n	a10, a8, a9
	l32r	a9, .LCPI23_5
	add.n	a9, a10, a9
	l8ui	a11, a9, 0
	beqi	a11, 2, .LBB23_18
	movi.n	a9, 1
	and	a11, a11, a9
	bnez	a11, .LBB23_17
	l32r	a11, .LCPI23_4
	add.n	a11, a10, a11
	l32r	a10, .LCPI23_6
	add.n	a12, a8, a10
	l32r	a10, .LCPI23_6
	mov.n	a13, a2
	j	.LBB23_10
.LBB23_9:
	addi	a13, a13, 16
	l32r	a14, .LCPI23_8
	beq	a13, a14, .LBB23_13
.LBB23_10:
	add.n	a14, a8, a13
	add.n	a15, a14, a10
	l32i.n	a15, a15, 0
	beqi	a15, -1, .LBB23_9
	and	a15, a15, a9
	beqz	a15, .LBB23_9
	l32r	a15, .LCPI23_7
	add.n	a14, a14, a15
	l32i.n	a14, a14, 0
	bne	a14, a4, .LBB23_9
	j	.LBB23_17
.LBB23_13:
	l32i	a10, a11, 404
	movi.n	a8, 24
	bltu	a8, a10, .LBB23_21
	addx2	a8, a10, a11
	l16ui	a10, a8, 408
	bgeui	a10, 256, .LBB23_22
	_slli	a8, a10, 4
	add.n	a8, a12, a8
	l32i.n	a10, a8, 0
	beqi	a10, -1, .LBB23_19
	s32i.n	a4, a8, 4
	s32i.n	a9, a8, 0
	movi	a8, 459
	add.n	a8, a11, a8
	s8i	a9, a8, 0
	mov.n	a2, a9
.LBB23_17:
	retw.n
.LBB23_18:
	l32r	a10, .LCPI23_15
	l32r	a8, .LCPI23_16
	callx8	a8
.LBB23_19:
	l32r	a10, .LCPI23_13
	l32r	a8, .LCPI23_14
	callx8	a8
.LBB23_20:
	l32r	a12, .LCPI23_1
	l32r	a8, .LCPI23_2
	callx8	a8
.LBB23_21:
	movi.n	a11, 25
	l32r	a12, .LCPI23_9
	l32r	a8, .LCPI23_10
	callx8	a8
.LBB23_22:
	movi	a11, 256
	l32r	a12, .LCPI23_11
	l32r	a8, .LCPI23_12
	callx8	a8
.Lfunc_end23:
	.size	wanted_parent_presented, .Lfunc_end23-wanted_parent_presented

	.literal_position
	.literal .LCPI24_0, 4096
	.literal .LCPI24_1, 16512
	.literal .LCPI24_2, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.32
	.literal .LCPI24_3, _RNvNtNtCsl0oeNk2RCTH_4core5slice5index16slice_index_fail
	.literal .LCPI24_4, 4140
	.literal .LCPI24_5, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.31
	.literal .LCPI24_6, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI24_7, 33912
	.literal .LCPI24_8, 33926
	.literal .LCPI24_9, 24576
	.literal .LCPI24_10, 33922
	.literal .LCPI24_11, 4992
	.literal .LCPI24_12, 5000
	.literal .LCPI24_13, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.71
	.literal .LCPI24_14, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI24_15, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.30
	.literal .LCPI24_16, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.section	.text.wanted_parent_presented,"ax",@progbits
	.section	.text.wanted_parent_release,"ax",@progbits
	.global	wanted_parent_release
	.p2align	2
	.type	wanted_parent_release,@function
wanted_parent_release:
	entry	a1, 32
	movi.n	a8, 0
	mov.n	a10, a8
	j	.LBB24_2
.LBB24_1:
	addi	a10, a10, 32
	l32r	a9, .LCPI24_0
	beq	a10, a9, .LBB24_12
.LBB24_2:
	add.n	a9, a2, a10
	l32i.n	a11, a9, 4
	l32i.n	a12, a9, 0
	and	a11, a12, a11
	beqi	a11, -1, .LBB24_1
	l32i.n	a11, a9, 24
	bne	a11, a3, .LBB24_1
	l32i.n	a10, a9, 4
	l32i.n	a11, a9, 0
	and	a10, a11, a10
	bnei	a10, -1, .LBB24_5
	j	.LBB24_26
.LBB24_5:
	l8ui	a10, a9, 30
	movi.n	a11, 28
	and	a10, a10, a11
	bnei	a10, 12, .LBB24_12
	l32r	a10, .LCPI24_1
	add.n	a10, a2, a10
	l32i.n	a11, a10, 0
	movi.n	a10, 17
	bltu	a11, a10, .LBB24_7
	j	.LBB24_27
.LBB24_7:
	l32i.n	a12, a9, 20
	l32i.n	a13, a9, 16
	beqz	a11, .LBB24_13
	movi.n	a10, 56
	mull	a10, a11, a10
	l32r	a11, .LCPI24_4
	add.n	a11, a2, a11
	j	.LBB24_10
.LBB24_9:
	addi	a10, a10, -56
	addi	a11, a11, 56
	beqz	a10, .LBB24_13
.LBB24_10:
	addi	a14, a11, -40
	l32i.n	a14, a14, 0
	addi	a15, a11, -44
	l32i.n	a15, a15, 0
	and	a14, a15, a14
	beqi	a14, -1, .LBB24_9
	l32i.n	a14, a11, 0
	bne	a14, a3, .LBB24_9
.LBB24_12:
	mov.n	a2, a8
	retw.n
.LBB24_13:
	movi.n	a10, 1
	and	a8, a13, a10
	beqz	a8, .LBB24_28
	movi.n	a8, 0
	l32r	a13, .LCPI24_7
	l32r	a14, .LCPI24_8
	mov.n	a15, a8
	j	.LBB24_16
.LBB24_15:
	addi	a15, a15, 32
	l32r	a11, .LCPI24_9
	beq	a15, a11, .LBB24_12
.LBB24_16:
	add.n	a11, a4, a15
	add.n	a7, a11, a14
	l8ui	a7, a7, 0
	beqi	a7, 2, .LBB24_15
	add.n	a7, a11, a13
	l32i.n	a7, a7, 0
	bne	a7, a12, .LBB24_15
	l32r	a12, .LCPI24_8
	add.n	a12, a11, a12
	l8ui	a12, a12, 0
	beqi	a12, 2, .LBB24_29
	l32r	a12, .LCPI24_10
	add.n	a12, a11, a12
	l16ui	a12, a12, 0
	beqz	a12, .LBB24_12
	l32r	a8, .LCPI24_10
	add.n	a8, a11, a8
	addi.n	a11, a12, -1
	s16i	a11, a8, 0
	movi.n	a11, 0
	movi.n	a8, -1
	j	.LBB24_22
.LBB24_21:
	addi	a11, a11, 16
	l32r	a12, .LCPI24_0
	beq	a11, a12, .LBB24_25
.LBB24_22:
	add.n	a12, a2, a11
	l32r	a13, .LCPI24_11
	add.n	a13, a12, a13
	l32i.n	a13, a13, 0
	beqi	a13, -1, .LBB24_21
	l32r	a13, .LCPI24_12
	add.n	a13, a12, a13
	l32i.n	a13, a13, 0
	bne	a13, a3, .LBB24_21
	l32r	a13, .LCPI24_11
	add.n	a12, a12, a13
	s32i.n	a8, a12, 0
	j	.LBB24_21
.LBB24_25:
	s32i.n	a8, a9, 4
	s32i.n	a8, a9, 0
	mov.n	a8, a10
	mov.n	a2, a8
	retw.n
.LBB24_26:
	l32r	a10, .LCPI24_15
	l32r	a8, .LCPI24_16
	callx8	a8
.LBB24_27:
	movi.n	a10, 0
	movi.n	a12, 16
	l32r	a13, .LCPI24_2
	l32r	a8, .LCPI24_3
	callx8	a8
.LBB24_28:
	l32r	a10, .LCPI24_5
	l32r	a8, .LCPI24_6
	callx8	a8
.LBB24_29:
	l32r	a10, .LCPI24_13
	l32r	a8, .LCPI24_14
	callx8	a8
.Lfunc_end24:
	.size	wanted_parent_release, .Lfunc_end24-wanted_parent_release

	.literal_position
	.literal .LCPI25_0, 16512
	.literal .LCPI25_1, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.1
	.literal .LCPI25_2, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI25_3, 4100
	.literal .LCPI25_4, 9088
	.literal .LCPI25_5, 9547
	.literal .LCPI25_6, 4992
	.literal .LCPI25_7, 4096
	.literal .LCPI25_8, 2147483647
	.literal .LCPI25_9, 1048575
	.literal .LCPI25_10, 2146435072
	.literal .LCPI25_11, -1048576
	.literal .LCPI25_12, 2145386496
	.literal .LCPI25_13, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.74
	.literal .LCPI25_14, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI25_15, 5004
	.literal .LCPI25_16, 5000
	.literal .LCPI25_17, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.73
	.literal .LCPI25_18, _RNvNtNtCsl0oeNk2RCTH_4core5slice5index16slice_index_fail
	.literal .LCPI25_19, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.75
	.literal .LCPI25_20, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI25_21, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.72
	.literal .LCPI25_22, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.section	.text.wanted_parent_release,"ax",@progbits
	.section	.text.wanted_parent_select,"ax",@progbits
	.global	wanted_parent_select
	.p2align	2
	.type	wanted_parent_select,@function
wanted_parent_select:
	entry	a1, 80
	l32r	a8, .LCPI25_0
	add.n	a8, a2, a8
	l32i.n	a9, a8, 0
	movi.n	a8, 0
	beqz	a9, .LBB25_57
	addi.n	a10, a9, -1
	movi.n	a11, 16
	bgeu	a11, a9, .LBB25_2
	j	.LBB25_62
.LBB25_2:
	movi.n	a9, 56
	mull	a9, a10, a9
	add.n	a9, a2, a9
	l32r	a11, .LCPI25_3
	add.n	a11, a9, a11
	l32i.n	a11, a11, 0
	addmi	a9, a9, 4096
	l32i.n	a12, a9, 0
	and	a11, a12, a11
	bnei	a11, -1, .LBB25_3
	j	.LBB25_57
.LBB25_3:
	l32i.n	a11, a9, 40
	beq	a11, a3, .LBB25_4
	j	.LBB25_57
.LBB25_4:
	l8ui	a11, a9, 50
	beqi	a11, 1, .LBB25_5
	j	.LBB25_57
.LBB25_5:
	l8ui	a11, a9, 32
	movi	a13, 255
	and	a11, a11, a13
	bnez	a11, .LBB25_57
	movi	a11, 464
	mull	a10, a10, a11
	add.n	a10, a2, a10
	l32r	a11, .LCPI25_5
	add.n	a11, a10, a11
	l8ui	a11, a11, 0
	bnei	a11, 2, .LBB25_7
	j	.LBB25_59
.LBB25_7:
	l32r	a11, .LCPI25_4
	add.n	a12, a10, a11
	movi	a10, 458
	add.n	a11, a12, a10
	l8ui	a10, a11, 0
	bnez	a10, .LBB25_57
	movi.n	a10, 25
	bgeu	a10, a5, .LBB25_9
	j	.LBB25_57
.LBB25_9:
	s32i.n	a12, a1, 36
	s32i.n	a11, a1, 28
	l32i.n	a3, a9, 44
	l32r	a8, .LCPI25_6
	add.n	a8, a2, a8
	movi.n	a9, 0
	movi.n	a10, 1
	movi.n	a11, -1
	l32r	a12, .LCPI25_7
	mov.n	a15, a9
	mov.n	a14, a9
	j	.LBB25_11
.LBB25_10:
	add.n	a14, a14, a7
	addi	a15, a15, 16
	beq	a15, a12, .LBB25_13
.LBB25_11:
	add.n	a7, a8, a15
	l32i.n	a6, a7, 0
	mov.n	a7, a10
	beq	a6, a11, .LBB25_10
	mov.n	a7, a9
	j	.LBB25_10
.LBB25_13:
	bgeu	a14, a5, .LBB25_15
	movi.n	a8, 0
	mov.n	a2, a8
	retw.n
.LBB25_15:
	beqz	a5, .LBB25_50
	_slli	a8, a5, 4
	add.n	a8, a4, a8
	s32i.n	a8, a1, 16
	addi.n	a8, a5, 1
	s32i.n	a8, a1, 12
	movi.n	a8, 0
	movi.n	a10, 24
	movi.n	a12, 1
	mov.n	a7, a8
	mov.n	a6, a8
	mov.n	a14, a4
	s32i.n	a3, a1, 8
	s32i.n	a10, a1, 0
.LBB25_17:
	l16ui	a15, a14, 8
	beqz	a15, .LBB25_57
	l8ui	a11, a14, 10
	bgeu	a10, a11, .LBB25_19
	j	.LBB25_57
.LBB25_19:
	s32i.n	a6, a1, 24
	s32i.n	a14, a1, 40
	l32i.n	a6, a14, 0
	mov.n	a14, a12
	beq	a6, a8, .LBB25_21
	mov.n	a14, a8
.LBB25_21:
	s32i.n	a7, a1, 20
	l32i.n	a9, a1, 40
	l32i.n	a10, a9, 4
	l32r	a9, .LCPI25_8
	and	a9, a10, a9
	sub	a3, a9, a14
	l32r	a14, .LCPI25_9
	mov.n	a7, a12
	bltu	a3, a14, .LBB25_22
	j	.LBB25_38
.LBB25_22:
	s32i.n	a7, a1, 4
	mov.n	a7, a12
	bne	a6, a8, .LBB25_23
	j	.LBB25_39
.LBB25_23:
	s32i.n	a7, a1, 32
	beq	a3, a14, .LBB25_24
	j	.LBB25_40
.LBB25_24:
	mov.n	a3, a12
	blt	a10, a8, .LBB25_26
.LBB25_25:
	mov.n	a3, a8
.LBB25_26:
	l32r	a10, .LCPI25_10
	xor	a14, a9, a10
	or	a14, a6, a14
	mov.n	a6, a12
	beq	a14, a8, .LBB25_27
	j	.LBB25_41
.LBB25_27:
	mov.n	a14, a12
	blt	a10, a9, .LBB25_28
	j	.LBB25_42
.LBB25_28:
	beq	a9, a10, .LBB25_30
.LBB25_29:
	mov.n	a7, a14
.LBB25_30:
	l32r	a10, .LCPI25_11
	add.n	a10, a9, a10
	l32r	a14, .LCPI25_12
	mov.n	a9, a12
	bltu	a10, a14, .LBB25_32
	mov.n	a9, a8
.LBB25_32:
	l32i.n	a10, a1, 32
	and	a10, a10, a3
	or	a10, a10, a6
	or	a10, a10, a7
	and	a9, a9, a3
	or	a9, a10, a9
	bnez	a9, .LBB25_57
	l32i.n	a9, a1, 12
	l32i.n	a6, a1, 24
	bne	a6, a9, .LBB25_34
	j	.LBB25_60
.LBB25_34:
	addi.n	a6, a6, 1
	l32i.n	a9, a1, 40
	addi	a9, a9, 16
	s32i.n	a9, a1, 40
	l32i.n	a7, a1, 20
	mov.n	a9, a7
	mov.n	a10, a4
	l32i.n	a3, a1, 8
.LBB25_35:
	beqz	a9, .LBB25_43
	l16ui	a14, a10, 8
	bne	a14, a15, .LBB25_37
	j	.LBB25_57
.LBB25_37:
	l8ui	a14, a10, 10
	addi	a9, a9, -16
	addi	a10, a10, 16
	and	a14, a14, a13
	bne	a14, a11, .LBB25_35
	j	.LBB25_57
.LBB25_38:
	mov.n	a7, a8
	s32i.n	a7, a1, 4
	mov.n	a7, a12
	beq	a6, a8, .LBB25_39
	j	.LBB25_23
.LBB25_39:
	mov.n	a7, a8
	s32i.n	a7, a1, 32
	bne	a3, a14, .LBB25_40
	j	.LBB25_24
.LBB25_40:
	l32i.n	a14, a1, 4
	s32i.n	a14, a1, 32
	mov.n	a3, a12
	blt	a10, a8, .LBB25_63
	j	.LBB25_25
.LBB25_63:
	j	.LBB25_26
.LBB25_41:
	mov.n	a6, a8
	mov.n	a14, a12
	bge	a10, a9, .LBB25_42
	j	.LBB25_28
.LBB25_42:
	mov.n	a14, a8
	bne	a9, a10, .LBB25_64
	j	.LBB25_30
.LBB25_64:
	j	.LBB25_29
.LBB25_43:
	addi	a7, a7, 16
	l32i.n	a9, a1, 16
	l32i.n	a10, a1, 0
	l32i.n	a14, a1, 40
	beq	a14, a9, .LBB25_44
	j	.LBB25_17
.LBB25_44:
	l32i.n	a9, a1, 36
	s32i	a5, a9, 400
	movi	a8, 408
	add.n	a8, a9, a8
	movi.n	a11, 0
	mov.n	a13, a11
	j	.LBB25_46
.LBB25_45:
	l32r	a12, .LCPI25_15
	add.n	a12, a7, a12
	s8i	a11, a12, 0
	l32r	a12, .LCPI25_16
	add.n	a12, a7, a12
	s32i.n	a3, a12, 0
	l32r	a12, .LCPI25_6
	add.n	a12, a7, a12
	s32i.n	a11, a12, 0
	_slli	a12, a13, 4
	l32i.n	a15, a1, 36
	add.n	a12, a15, a12
	l32i.n	a15, a4, 4
	s32i.n	a15, a12, 4
	l32i.n	a15, a4, 12
	s32i.n	a15, a12, 12
	l32i.n	a15, a4, 8
	s32i.n	a15, a12, 8
	l32i.n	a15, a4, 0
	s32i.n	a15, a12, 0
	addx2	a12, a13, a8
	s16i	a10, a12, 0
	mov.n	a13, a14
	mov.n	a4, a9
	l32i.n	a10, a1, 16
	beq	a9, a10, .LBB25_51
.LBB25_46:
	addi.n	a14, a13, 1
	addi	a9, a4, 16
	l32r	a12, .LCPI25_6
	mov.n	a15, a11
	mov.n	a10, a11
.LBB25_47:
	add.n	a7, a2, a15
	add.n	a6, a7, a12
	l32i.n	a6, a6, 0
	beqi	a6, -1, .LBB25_45
	addi	a15, a15, 16
	addi.n	a10, a10, 1
	l32r	a7, .LCPI25_7
	bne	a15, a7, .LBB25_47
	l32r	a10, .LCPI25_13
	l32r	a8, .LCPI25_14
	callx8	a8
.LBB25_50:
	movi.n	a8, 0
	l32i.n	a9, a1, 36
	s32i	a8, a9, 400
.LBB25_51:
	movi.n	a8, 1
	l32i.n	a9, a1, 28
	s8i	a8, a9, 0
	movi.n	a9, 0
	mov.n	a10, a9
	j	.LBB25_53
.LBB25_52:
	addi	a10, a10, 32
	l32r	a11, .LCPI25_7
	beq	a10, a11, .LBB25_58
.LBB25_53:
	add.n	a11, a2, a10
	l32i.n	a12, a11, 4
	l32i.n	a13, a11, 0
	and	a12, a13, a12
	beqi	a12, -1, .LBB25_52
	l32i.n	a12, a11, 24
	bne	a12, a3, .LBB25_52
	l32i.n	a9, a11, 4
	l32i.n	a10, a11, 0
	and	a9, a10, a9
	beqi	a9, -1, .LBB25_61
	s8i	a5, a11, 29
.LBB25_57:
	mov.n	a2, a8
	retw.n
.LBB25_58:
	mov.n	a8, a9
	mov.n	a2, a8
	retw.n
.LBB25_59:
	l32r	a10, .LCPI25_21
	l32r	a8, .LCPI25_22
	callx8	a8
.LBB25_60:
	movi.n	a10, 0
	l32r	a13, .LCPI25_17
	l32r	a8, .LCPI25_18
	l32i.n	a11, a1, 12
	mov.n	a12, a5
	callx8	a8
.LBB25_61:
	l32r	a10, .LCPI25_19
	l32r	a8, .LCPI25_20
	callx8	a8
.LBB25_62:
	l32r	a12, .LCPI25_1
	l32r	a8, .LCPI25_2
	callx8	a8
.Lfunc_end25:
	.size	wanted_parent_select, .Lfunc_end25-wanted_parent_select

	.literal_position
	.literal .LCPI26_0, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.34
	.literal .LCPI26_1, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI26_2, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.35
	.literal .LCPI26_3, 33554431
	.literal .LCPI26_4, 2147483647
	.literal .LCPI26_5, 1048575
	.literal .LCPI26_6, 2146435072
	.literal .LCPI26_7, -1048576
	.literal .LCPI26_8, 2145386496
	.literal .LCPI26_9, -858993459
	.literal .LCPI26_10, 1431655765
	.literal .LCPI26_11, 858993459
	.literal .LCPI26_12, 252645135
	.literal .LCPI26_13, 16843009
	.literal .LCPI26_14, __floatunsidf
	.literal .LCPI26_15, __muldf3
	.literal .LCPI26_16, __adddf3
	.literal .LCPI26_17, memcpy
	.literal .LCPI26_18, memcpy
	.literal .LCPI26_19, _RNvMs3_NtCsjJ35ykBksse_12wanted_round18renderer_admissionNtB5_10Dispatcher5admit
	.literal .LCPI26_20, memset
	.literal .LCPI26_21, 65535
	.literal .LCPI26_22, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.36
	.literal .LCPI26_23, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.section	.text.wanted_parent_select,"ax",@progbits
	.section	.text.wanted_parent_select_bound,"ax",@progbits
	.global	wanted_parent_select_bound
	.p2align	2
	.type	wanted_parent_select_bound,@function
wanted_parent_select_bound:
	entry	a1, 1312
	mov.n	a7, a2
	movi	a8, 255
	s32i.n	a8, a1, 60
	and	a10, a3, a8
	movi	a8, 146
	bgeu	a8, a10, .LBB26_1
	j	.LBB26_58
.LBB26_1:
	_slli	a8, a10, 5
	l32r	a9, .LCPI26_2
	add.n	a9, a9, a8
	l8ui	a10, a9, 29
	movi.n	a2, 0
	movi.n	a8, 1
	bgeu	a8, a10, .LBB26_2
	j	.LBB26_56
.LBB26_2:
	l8ui	a10, a4, 33
	l32i.n	a11, a1, 60
	and	a10, a10, a11
	bnei	a10, 2, .LBB26_3
	j	.LBB26_56
.LBB26_3:
	l32i.n	a11, a4, 8
	l32r	a10, .LCPI26_3
	bgeu	a10, a11, .LBB26_4
	j	.LBB26_35
.LBB26_4:
	s32i.n	a11, a1, 44
	l32i.n	a10, a9, 20
	s32i.n	a10, a1, 56
	l32i.n	a10, a9, 16
	movi.n	a9, 0
	mov.n	a11, a8
	s32i.n	a10, a1, 52
	beq	a10, a9, .LBB26_6
	mov.n	a11, a9
.LBB26_6:
	l32r	a10, .LCPI26_4
	l32i.n	a12, a1, 56
	and	a10, a12, a10
	sub	a12, a10, a11
	l32r	a14, .LCPI26_5
	mov.n	a15, a8
	bgeu	a12, a14, .LBB26_7
	j	.LBB26_23
.LBB26_7:
	mov.n	a15, a9
	mov.n	a11, a8
	l32i.n	a13, a1, 52
	bne	a13, a9, .LBB26_8
	j	.LBB26_24
.LBB26_8:
	mov.n	a13, a11
	beq	a12, a14, .LBB26_10
.LBB26_9:
	mov.n	a13, a15
.LBB26_10:
	s32i.n	a7, a1, 20
	s32i.n	a4, a1, 24
	mov.n	a12, a8
	l32i.n	a14, a1, 56
	blt	a14, a9, .LBB26_12
	mov.n	a12, a9
.LBB26_12:
	l32r	a14, .LCPI26_6
	xor	a15, a10, a14
	l32i.n	a7, a1, 52
	or	a7, a7, a15
	mov.n	a15, a8
	beq	a7, a9, .LBB26_25
	mov.n	a15, a9
	and	a7, a13, a12
	mov.n	a13, a8
	bge	a14, a10, .LBB26_26
.LBB26_14:
	or	a15, a7, a15
	beq	a10, a14, .LBB26_16
.LBB26_15:
	mov.n	a11, a13
.LBB26_16:
	or	a11, a15, a11
	l32r	a13, .LCPI26_7
	add.n	a10, a10, a13
	l32r	a13, .LCPI26_8
	bltu	a10, a13, .LBB26_18
	mov.n	a8, a9
.LBB26_18:
	and	a8, a8, a12
	or	a8, a11, a8
	l32i.n	a11, a1, 44
	bnez	a8, .LBB26_35
	s32i.n	a3, a1, 8
	movi.n	a7, 5
	movi.n	a13, 1
	movi.n	a8, 25
	mov.n	a9, a2
	j	.LBB26_21
.LBB26_20:
	addi.n	a9, a9, 1
	beq	a9, a8, .LBB26_27
.LBB26_21:
	ssr	a9
	srl	a10, a11
	and	a10, a10, a13
	beqz	a10, .LBB26_20
	l32r	a10, .LCPI26_9
	muluh	a10, a9, a10
	srli	a10, a10, 2
	mull	a10, a10, a7
	sub	a10, a9, a10
	ssl	a10
	sll	a10, a13
	or	a2, a10, a2
	j	.LBB26_20
.LBB26_23:
	mov.n	a11, a8
	l32i.n	a13, a1, 52
	beq	a13, a9, .LBB26_24
	j	.LBB26_8
.LBB26_24:
	mov.n	a11, a9
	mov.n	a13, a11
	beq	a12, a14, .LBB26_59
	j	.LBB26_9
.LBB26_59:
	j	.LBB26_10
.LBB26_25:
	and	a7, a13, a12
	mov.n	a13, a8
	blt	a14, a10, .LBB26_14
.LBB26_26:
	mov.n	a13, a9
	or	a15, a7, a15
	bne	a10, a14, .LBB26_15
	j	.LBB26_16
.LBB26_27:
	s32i.n	a5, a1, 12
	s32i.n	a6, a1, 16
	movi.n	a5, 0
	movi	a8, 1252
	add.n	a8, a1, a8
	s32i.n	a5, a8, 0
	movi	a8, 1248
	add.n	a8, a1, a8
	s32i.n	a5, a8, 0
	movi	a8, 1236
	add.n	a8, a1, a8
	s32i.n	a5, a8, 0
	movi	a8, 1232
	add.n	a8, a1, a8
	s32i.n	a5, a8, 0
	movi	a8, 1220
	add.n	a8, a1, a8
	s32i.n	a5, a8, 0
	movi	a8, 1216
	add.n	a8, a1, a8
	s32i.n	a5, a8, 0
	movi	a8, 1204
	add.n	a8, a1, a8
	s32i.n	a5, a8, 0
	movi	a8, 1200
	add.n	a8, a1, a8
	s32i.n	a5, a8, 0
	movi	a8, 1188
	add.n	a8, a1, a8
	s32i.n	a5, a8, 0
	movi	a8, 1184
	add.n	a8, a1, a8
	s32i.n	a5, a8, 0
	movi	a8, 1172
	add.n	a8, a1, a8
	s32i.n	a5, a8, 0
	movi	a8, 1168
	add.n	a8, a1, a8
	s32i.n	a5, a8, 0
	movi	a8, 1156
	add.n	a8, a1, a8
	s32i.n	a5, a8, 0
	movi	a8, 1152
	add.n	a8, a1, a8
	s32i.n	a5, a8, 0
	movi	a8, 1140
	add.n	a8, a1, a8
	s32i.n	a5, a8, 0
	movi	a8, 1136
	add.n	a8, a1, a8
	s32i.n	a5, a8, 0
	movi	a8, 1124
	add.n	a8, a1, a8
	s32i.n	a5, a8, 0
	movi	a8, 1120
	add.n	a8, a1, a8
	s32i.n	a5, a8, 0
	movi	a8, 1108
	add.n	a8, a1, a8
	s32i.n	a5, a8, 0
	movi	a8, 1104
	add.n	a8, a1, a8
	s32i.n	a5, a8, 0
	movi	a8, 1092
	add.n	a8, a1, a8
	s32i.n	a5, a8, 0
	movi	a8, 1088
	add.n	a8, a1, a8
	s32i.n	a5, a8, 0
	movi	a8, 1076
	add.n	a8, a1, a8
	s32i.n	a5, a8, 0
	movi	a8, 1072
	add.n	a8, a1, a8
	s32i.n	a5, a8, 0
	movi	a8, 1060
	add.n	a8, a1, a8
	s32i.n	a5, a8, 0
	movi	a8, 1056
	add.n	a8, a1, a8
	s32i.n	a5, a8, 0
	movi	a8, 1044
	add.n	a8, a1, a8
	s32i.n	a5, a8, 0
	movi	a8, 1040
	add.n	a8, a1, a8
	s32i.n	a5, a8, 0
	movi	a8, 1028
	add.n	a8, a1, a8
	s32i.n	a5, a8, 0
	movi	a8, 1024
	add.n	a8, a1, a8
	s32i.n	a5, a8, 0
	s32i	a5, a1, 1012
	s32i	a5, a1, 1008
	s32i	a5, a1, 996
	s32i	a5, a1, 992
	s32i	a5, a1, 980
	s32i	a5, a1, 976
	s32i	a5, a1, 964
	s32i	a5, a1, 960
	s32i	a5, a1, 948
	s32i	a5, a1, 944
	s32i	a5, a1, 932
	s32i	a5, a1, 928
	s32i	a5, a1, 916
	s32i	a5, a1, 912
	s32i	a5, a1, 900
	s32i	a5, a1, 896
	s32i	a5, a1, 884
	s32i	a5, a1, 880
	s32i	a5, a1, 868
	s32i	a5, a1, 864
	movi	a8, 400
	s32i	a8, a1, 64
	movi.n	a8, 2
	s32i.n	a8, a1, 40
	l32r	a8, .LCPI26_14
	s32i.n	a8, a1, 36
	l32r	a8, .LCPI26_15
	s32i.n	a8, a1, 32
	l32r	a8, .LCPI26_16
	s32i.n	a8, a1, 28
	mov.n	a6, a5
	mov.n	a3, a5
	s32i.n	a13, a1, 48
	j	.LBB26_29
.LBB26_28:
	addi	a3, a3, 16
	addi.n	a6, a6, 1
	l32i	a8, a1, 64
	bne	a3, a8, .LBB26_29
	j	.LBB26_31
.LBB26_29:
	ssr	a6
	srl	a8, a11
	and	a8, a8, a13
	beqz	a8, .LBB26_28
	l32r	a8, .LCPI26_9
	muluh	a8, a6, a8
	srli	a8, a8, 2
	mull	a8, a8, a7
	sub	a8, a6, a8
	movi	a9, 864
	add.n	a9, a1, a9
	addi	a9, a9, 0
	add.n	a4, a9, a3
	s32i.n	a5, a4, 4
	s32i.n	a13, a4, 0
	ssl	a8
	l32i.n	a8, a1, 40
	sll	a8, a8
	addi.n	a8, a8, -1
	and	a8, a8, a2
	l32i.n	a9, a1, 60
	and	a8, a8, a9
	srli	a9, a8, 1
	l32r	a10, .LCPI26_10
	and	a9, a9, a10
	sub	a8, a8, a9
	l32r	a9, .LCPI26_11
	and	a10, a8, a9
	srli	a8, a8, 2
	and	a8, a8, a9
	add.n	a8, a10, a8
	srli	a9, a8, 4
	add.n	a8, a8, a9
	l32r	a9, .LCPI26_12
	and	a8, a8, a9
	l32r	a9, .LCPI26_13
	mull	a8, a8, a9
	extui	a10, a8, 24, 8
	l32i.n	a8, a1, 36
	callx8	a8
	mov.n	a12, a10
	mov.n	a13, a11
	l32i.n	a10, a1, 52
	l32i.n	a11, a1, 56
	l32i.n	a8, a1, 32
	callx8	a8
	mov.n	a12, a5
	mov.n	a13, a5
	l32i.n	a8, a1, 28
	callx8	a8
	l32i.n	a13, a1, 48
	s32i.n	a11, a4, 12
	l32i.n	a11, a1, 44
	s32i.n	a10, a4, 8
	j	.LBB26_28
.LBB26_31:
	movi	a8, 873
	add.n	a8, a1, a8
	l8ui	a6, a8, 0
	movi	a8, 872
	add.n	a8, a1, a8
	l8ui	a7, a8, 0
	l32i	a4, a1, 868
	l32i	a5, a1, 864
	movi	a8, 864
	add.n	a8, a1, a8
	addi	a8, a8, 0
	addi.n	a11, a8, 10
	movi	a8, 474
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi	a12, 390
	l32r	a8, .LCPI26_17
	callx8	a8
	and	a8, a5, a4
	beqi	a8, -1, .LBB26_35
	addi	a8, a1, 72
	addi.n	a10, a8, 10
	movi	a8, 474
	add.n	a8, a1, a8
	addi	a11, a8, 0
	movi	a12, 390
	l32r	a8, .LCPI26_18
	callx8	a8
	s32i	a4, a1, 76
	s32i	a5, a1, 72
	s8i	a6, a1, 81
	s8i	a7, a1, 80
	l32r	a8, .LCPI26_19
	l32i.n	a10, a1, 20
	l32i.n	a11, a1, 8
	l32i.n	a12, a1, 24
	l32i.n	a13, a1, 12
	l32i.n	a7, a1, 16
	mov.n	a14, a7
	callx8	a8
	mov.n	a5, a11
	l32i.n	a8, a1, 48
	and	a8, a10, a8
	beqz	a8, .LBB26_35
	movi	a8, 864
	add.n	a8, a1, a8
	addi	a10, a8, 0
	movi.n	a6, 0
	movi	a12, 404
	l32r	a8, .LCPI26_20
	mov.n	a11, a6
	callx8	a8
	l32i.n	a9, a7, 8
	l32i.n	a8, a7, 12
	beqz	a8, .LBB26_48
	addi.n	a8, a8, 2
	addi.n	a9, a9, 2
	mov.n	a10, a6
	mov.n	a11, a6
	l32i.n	a2, a1, 48
	l32i.n	a3, a1, 48
	j	.LBB26_38
.LBB26_35:
	movi.n	a2, 0
	retw.n
.LBB26_36:
	_slli	a14, a6, 4
	movi	a15, 864
	add.n	a15, a1, a15
	addi	a15, a15, 0
	add.n	a14, a15, a14
	s32i.n	a13, a14, 0
	s8i	a11, a14, 10
	s16i	a7, a14, 8
	s32i.n	a12, a14, 4
	movi	a12, 1264
	add.n	a12, a1, a12
	l32i.n	a12, a12, 0
	addi.n	a6, a12, 1
	movi	a12, 1264
	add.n	a12, a1, a12
	s32i.n	a6, a12, 0
	l32i.n	a2, a1, 48
.LBB26_37:
	addi	a10, a10, 16
	addi.n	a11, a11, 1
	addi.n	a8, a8, 6
	addi.n	a9, a9, 6
	l32i	a12, a1, 64
	bne	a10, a12, .LBB26_38
	j	.LBB26_56
.LBB26_38:
	ssr	a11
	srl	a12, a5
	and	a13, a12, a2
	addi	a12, a1, 72
	beqz	a13, .LBB26_37
	add.n	a14, a12, a10
	l32i.n	a12, a14, 12
	l32i.n	a13, a14, 8
	l32i.n	a14, a14, 0
	addi	a15, a8, -2
	l16ui	a15, a15, 0
	and	a7, a15, a2
	addi	a15, a9, -2
	l16ui	a4, a15, 0
	addi	a15, a1, 70
	bnez	a7, .LBB26_41
	and	a4, a4, a3
	beqz	a4, .LBB26_57
.LBB26_41:
	movi.n	a15, 0
	bne	a7, a15, .LBB26_43
	l16ui	a15, a9, 0
	l16ui	a7, a9, 2
	j	.LBB26_44
.LBB26_43:
	l16ui	a15, a8, 0
	l16ui	a7, a8, 2
.LBB26_44:
	_slli	a7, a7, 16
	or	a7, a7, a15
	l32r	a15, .LCPI26_21
	and	a4, a7, a15
	movi	a15, 474
	add.n	a15, a1, a15
	addi	a15, a15, 0
	beqz	a4, .LBB26_57
	l32i.n	a15, a1, 48
	and	a14, a14, a15
	movi	a15, 474
	add.n	a15, a1, a15
	addi	a15, a15, 0
	beqz	a14, .LBB26_57
	movi.n	a14, 24
	bltu	a14, a6, .LBB26_47
	j	.LBB26_36
.LBB26_47:
	movi.n	a11, 25
	l32r	a12, .LCPI26_22
	l32r	a8, .LCPI26_23
	mov.n	a10, a6
	callx8	a8
.LBB26_48:
	addi.n	a8, a9, 2
	movi.n	a6, 0
	movi.n	a2, 1
	mov.n	a9, a6
	mov.n	a10, a6
	movi.n	a7, 1
	j	.LBB26_50
.LBB26_49:
	addi	a9, a9, 16
	addi.n	a10, a10, 1
	addi.n	a8, a8, 6
	l32i	a11, a1, 64
	beq	a9, a11, .LBB26_56
.LBB26_50:
	ssr	a10
	srl	a11, a5
	and	a12, a11, a2
	addi	a11, a1, 72
	beqz	a12, .LBB26_49
	add.n	a13, a11, a9
	l32i.n	a11, a13, 12
	l32i.n	a12, a13, 8
	l32i.n	a14, a13, 0
	addi	a13, a8, -2
	l16ui	a13, a13, 0
	and	a13, a13, a7
	addi	a15, a1, 70
	beqz	a13, .LBB26_57
	l16ui	a13, a8, 0
	l16ui	a15, a8, 2
	_slli	a15, a15, 16
	or	a13, a15, a13
	l32r	a15, .LCPI26_21
	and	a4, a13, a15
	movi	a15, 474
	add.n	a15, a1, a15
	addi	a15, a15, 0
	beqz	a4, .LBB26_57
	and	a14, a14, a7
	movi	a15, 474
	add.n	a15, a1, a15
	addi	a15, a15, 0
	beqz	a14, .LBB26_57
	movi.n	a14, 24
	bltu	a14, a6, .LBB26_47
	_slli	a14, a6, 4
	movi	a15, 864
	add.n	a15, a1, a15
	addi	a15, a15, 0
	add.n	a14, a15, a14
	s32i.n	a12, a14, 0
	s8i	a10, a14, 10
	s16i	a13, a14, 8
	s32i.n	a11, a14, 4
	movi	a11, 1264
	add.n	a11, a1, a11
	l32i.n	a11, a11, 0
	addi.n	a6, a11, 1
	movi	a11, 1264
	add.n	a11, a1, a11
	s32i.n	a6, a11, 0
	j	.LBB26_49
.LBB26_56:
	retw.n
.LBB26_57:
	movi.n	a2, 0
	s8i	a2, a15, 0
	retw.n
.LBB26_58:
	movi	a11, 147
	l32r	a12, .LCPI26_0
	l32r	a8, .LCPI26_1
	callx8	a8
.Lfunc_end26:
	.size	wanted_parent_select_bound, .Lfunc_end26-wanted_parent_select_bound

	.literal_position
	.literal .LCPI27_0, 16528
	.section	.text.wanted_parent_select_bound,"ax",@progbits
	.section	.text.wanted_parent_starts_bytes,"ax",@progbits
	.global	wanted_parent_starts_bytes
	.p2align	2
	.type	wanted_parent_starts_bytes,@function
wanted_parent_starts_bytes:
	entry	a1, 32
	l32r	a2, .LCPI27_0
	retw.n
.Lfunc_end27:
	.size	wanted_parent_starts_bytes, .Lfunc_end27-wanted_parent_starts_bytes

	.literal_position
	.literal .LCPI28_0, 4096
	.literal .LCPI28_1, 16520
	.literal .LCPI28_2, 16512
	.literal .LCPI28_3, .Lanon.93d6ff7eaa80771c1d08b368c350d3cc.25
	.literal .LCPI28_4, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI28_5, 4146
	.literal .LCPI28_6, 4144
	.literal .LCPI28_7, 4140
	.literal .LCPI28_8, 4136
	.literal .LCPI28_9, 4129
	.literal .LCPI28_10, 4128
	.literal .LCPI28_11, 4120
	.literal .LCPI28_12, 4114
	.literal .LCPI28_13, 4112
	.literal .LCPI28_14, 4100
	.section	.text.wanted_parent_starts_bytes,"ax",@progbits
	.section	.text.wanted_parent_timer,"ax",@progbits
	.global	wanted_parent_timer
	.p2align	2
	.type	wanted_parent_timer,@function
wanted_parent_timer:
	entry	a1, 32
	l8ui	a9, a3, 0
	movi.n	a8, 0
	bnei	a9, 1, .LBB28_6
	l32i.n	a11, a3, 4
	movi.n	a10, 0
	movi.n	a9, 2
	mov.n	a12, a10
	j	.LBB28_3
.LBB28_2:
	addi	a12, a12, 32
	l32r	a13, .LCPI28_0
	bne	a12, a13, .LBB28_3
	j	.LBB28_13
.LBB28_3:
	add.n	a13, a2, a12
	l32i.n	a14, a13, 4
	l32i.n	a15, a13, 0
	and	a14, a15, a14
	beqi	a14, -1, .LBB28_2
	l32i.n	a13, a13, 24
	bne	a13, a11, .LBB28_2
	l32r	a10, .LCPI28_2
	add.n	a10, a2, a10
	l32i.n	a10, a10, 0
	bnei	a10, 16, .LBB28_8
	j	.LBB28_12
.LBB28_6:
	l8ui	a12, a3, 1
	movi.n	a9, 4
	bgeu	a9, a12, .LBB28_7
	j	.LBB28_12
.LBB28_7:
	movi.n	a9, 3
	mov.n	a11, a8
	l32r	a10, .LCPI28_2
	add.n	a10, a2, a10
	l32i.n	a10, a10, 0
	bnei	a10, 16, .LBB28_8
	j	.LBB28_12
.LBB28_8:
	l32r	a13, .LCPI28_1
	add.n	a13, a2, a13
	l32i.n	a3, a13, 0
	beqi	a3, -1, .LBB28_11
	l32r	a8, .LCPI28_1
	add.n	a8, a2, a8
	addi.n	a13, a3, 1
	s32i.n	a13, a8, 0
	movi.n	a8, 15
	bltu	a8, a10, .LBB28_14
	movi.n	a8, 56
	mull	a8, a10, a8
	add.n	a8, a2, a8
	addmi	a13, a8, 4096
	movi.n	a10, 0
	s32i.n	a10, a13, 0
	l32r	a13, .LCPI28_5
	add.n	a13, a8, a13
	s8i	a10, a13, 0
	l32r	a13, .LCPI28_6
	add.n	a13, a8, a13
	s8i	a10, a13, 0
	l32r	a13, .LCPI28_7
	add.n	a13, a8, a13
	s32i.n	a11, a13, 0
	l32r	a11, .LCPI28_8
	add.n	a11, a8, a11
	s32i.n	a3, a11, 0
	l32r	a11, .LCPI28_9
	add.n	a11, a8, a11
	s8i	a12, a11, 0
	l32r	a11, .LCPI28_10
	add.n	a11, a8, a11
	s8i	a9, a11, 0
	l32r	a9, .LCPI28_11
	add.n	a9, a8, a9
	s32i.n	a10, a9, 0
	l32r	a9, .LCPI28_12
	add.n	a9, a8, a9
	s8i	a10, a9, 0
	l32r	a9, .LCPI28_13
	add.n	a9, a8, a9
	s16i	a10, a9, 0
	l32r	a9, .LCPI28_14
	add.n	a8, a8, a9
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI28_2
	add.n	a8, a2, a8
	l32i.n	a9, a8, 0
	addi.n	a9, a9, 1
	s32i.n	a9, a8, 0
	movi.n	a8, 1
.LBB28_11:
	mov.n	a2, a8
	retw.n
.LBB28_12:
	mov.n	a2, a8
	retw.n
.LBB28_13:
	mov.n	a8, a10
	mov.n	a2, a8
	retw.n
.LBB28_14:
	movi.n	a11, 16
	l32r	a12, .LCPI28_3
	l32r	a8, .LCPI28_4
	callx8	a8
.Lfunc_end28:
	.size	wanted_parent_timer, .Lfunc_end28-wanted_parent_timer

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.0,@object
	.section	.rodata.str1.1,"aMS",@progbits,1
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.0:
	.asciz	"/Users/xyz/Documents/Codex/2026-11-26/i-want-to-make-a-simulator/outputs/wanted-round/src/animation_starts.rs"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.0, 110

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.1,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.1,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.1:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.0
	.asciz	"m\000\000\000\177\001\000\000\033\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.1, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.2,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.2,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.2:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.0
	.asciz	"m\000\000\000\371\001\000\000\031\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.2, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.3,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.3,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.3:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.0
	.asciz	"m\000\000\000\371\001\000\000(\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.3, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.4,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.4,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.4:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.0
	.asciz	"m\000\000\000\376\001\000\0002\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.4, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.5,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.5,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.5:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.0
	.asciz	"m\000\000\000\003\002\000\000)\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.5, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.6,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.6,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.6:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.0
	.asciz	"m\000\000\000\b\002\000\000)\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.6, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.7,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.7,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.7:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.0
	.asciz	"m\000\000\000\b\002\000\000;\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.7, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.8,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.8,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.8:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.0
	.asciz	"m\000\000\000\n\002\000\000)\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.8, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.9,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.9,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.9:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.0
	.asciz	"m\000\000\000\017\002\000\000*\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.9, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.10,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.10,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.10:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.0
	.asciz	"m\000\000\000<\002\000\000-\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.10, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.11,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.11,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.11:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.0
	.asciz	"m\000\000\000>\002\000\000:\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.11, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.12,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.12,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.12:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.0
	.asciz	"m\000\000\000T\002\000\000,\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.12, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.13,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.13,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.13:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.0
	.asciz	"m\000\000\000X\002\000\0005\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.13, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.14,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.14,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.14:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.0
	.asciz	"m\000\000\000c\002\000\000,\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.14, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.15,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.15,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.15:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.0
	.asciz	"m\000\000\000j\002\000\0005\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.15, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.16,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.16,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.16:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.0
	.asciz	"m\000\000\000v\002\000\000+\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.16, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.17,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.17,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.17:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.0
	.asciz	"m\000\000\000\207\002\000\000=\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.17, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.18,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.18,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.18:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.0
	.asciz	"m\000\000\000\234\002\000\000,\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.18, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.19,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.19,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.19:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.0
	.asciz	"m\000\000\000\235\002\000\000-\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.19, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.20,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.20,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.20:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.0
	.asciz	"m\000\000\000\235\002\000\000J\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.20, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.21,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.21,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.21:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.0
	.asciz	"m\000\000\0000\002\000\000>\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.21, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.22,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.22,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.22:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.0
	.asciz	"m\000\000\000\034\002\000\000-\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.22, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.23,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.23,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.23:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.0
	.asciz	"m\000\000\000 \002\000\000Y\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.23, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.24,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.24,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.24:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.0
	.asciz	"m\000\000\000 \002\000\0001\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.24, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.25,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.25,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.25:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.0
	.asciz	"m\000\000\0008\001\000\000\t\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.25, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.26,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.26,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.26:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.0
	.asciz	"m\000\000\000n\001\000\000\021\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.26, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.27,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.27,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.27:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.0
	.asciz	"m\000\000\000n\001\000\0003\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.27, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.28,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.28,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.28:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.0
	.asciz	"m\000\000\000\340\001\000\000 \000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.28, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.29,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.29,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.29:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.0
	.asciz	"m\000\000\000\342\001\000\000*\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.29, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.30,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.30,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.30:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.0
	.asciz	"m\000\000\000\313\002\000\000 \000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.30, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.31,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.31,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.31:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.0
	.asciz	"m\000\000\000\325\002\000\000\037\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.31, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.32,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.32,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.32:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.0
	.asciz	"m\000\000\000\316\002\000\000\032\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.32, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.33,@object
	.section	.rodata.str1.1,"aMS",@progbits,1
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.33:
	.asciz	"/Users/xyz/Documents/Codex/2026-11-26/i-want-to-make-a-simulator/outputs/wanted-round/src/renderer_admission/mod.rs"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.33, 116

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.34,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.34,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.34:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.33
	.asciz	"s\000\000\000;\000\000\000\n\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.34, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.35,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.35,"a",@progbits
	.p2align	3, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.35:
	.asciz	"\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?\000\000\002\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?\002\000\005\000\000\000\000\001\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?\005\000\t\000\000\000\000\002\001\000\000\000\000\000\000\000\232\231\231\231\231\231\351?\000\000\000\000\000\000\000\000\t\000\r\000\000\000\000\003\001\000\000\000\000\000\000\000\232\231\231\231\231\231\271?\000\000\000\000\000\000\000\000\r\000\020\000\000\001\000\004\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\271?\020\000\023\000\000\001\000\005\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\023\000\026\000\000\001\000\006\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?\026\000\030\000\000\000\001\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?\030\000\033\000\000\000\001\001\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?\033\000\037\000\000\000\001\002\001\000\000\000\000\000\000\000\232\231\231\231\231\231\351?\000\000\000\000\000\000\000\000\037\000#\000\000\000\001\003\001\000\000\000\000\000\000\000\232\231\231\231\231\231\271?\000\000\000\000\000\000\000\000#\000&\000\000\001\001\004\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\271?&\000)\000\000\001\001\005\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000)\000,\000\000\001\001\006\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?,\000.\000\000\000\002\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?.\0001\000\000\000\002\001\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?1\0005\000\000\000\002\002\001\000\000\000\000\000\000\000\232\231\231\231\231\231\351?\000\000\000\000\000\000\000\0005\0009\000\000\000\002\003\001\000\000\000\000\000\000\000\232\231\231\231\231\231\271?\000\000\000\000\000\000\000\0009\000<\000\000\001\002\004\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\271?<\000?\000\000\001\002\005\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000?\000B\000\000\001\002\006\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?B\000D\000\000\000\003\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?D\000G\000\000\000\003\001\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?G\000K\000\000\000\003\002\001\000\000\000\000\000\000\000\232\231\231\231\231\231\351?\000\000\000\000\000\000\000\000K\000O\000\000\000\003\003\001\000\000\000\000\000\000\000\232\231\231\231\231\231\271?\000\000\000\000\000\000\000\000O\000R\000\000\001\003\004\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\271?R\000U\000\000\001\003\005\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000U\000X\000\000\001\003\006\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?X\000Z\000\000\000\004\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?Z\000]\000\000\000\004\001\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?]\000a\000\000\000\004\002\001\000\000\000\000\000\000\000\232\231\231\231\231\231\351?\000\000\000\000\000\000\000\000a\000e\000\000\000\004\003\001\000\000\000\000\000\000\000\232\231\231\231\231\231\271?\000\000\000\000\000\000\000\000e\000h\000\000\001\004\004\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\271?h\000k\000\000\001\004\005\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000k\000n\000\000\001\004\006\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?n\000p\000\000\000\005\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?p\000s\000\000\000\005\001\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?s\000w\000\000\000\005\002\001\000\000\000\000\000\000\000\232\231\231\231\231\231\351?\000\000\000\000\000\000\000\000w\000{\000\000\000\005\003\001\000\000\000\000\000\000\000\232\231\231\231\231\231\271?\000\000\000\000\000\000\000\000{\000~\000\000\001\005\004\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\271?~\000\201\000\000\001\005\005\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\201\000\204\000\000\001\005\006\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?\204\000\206\000\000\000\006\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?\206\000\211\000\000\000\006\001\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?\211\000\215\000\000\000\006\002\001\000\000\000\000\000\000\000\232\231\231\231\231\231\351?\000\000\000\000\000\000\000\000\215\000\221\000\000\000\006\003\001\000\000\000\000\000\000\000\232\231\231\231\231\231\271?\000\000\000\000\000\000\000\000\221\000\224\000\000\001\006\004\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\271?\224\000\227\000\000\001\006\005\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\227\000\232\000\000\001\006\006\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?\232\000\234\000\000\000\007\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?\234\000\237\000\000\000\007\001\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?\237\000\243\000\000\000\007\002\001\000\000\000\000\000\000\000\232\231\231\231\231\231\351?\000\000\000\000\000\000\000\000\243\000\247\000\000\000\007\003\001\000\000\000\000\000\000\000\232\231\231\231\231\231\271?\000\000\000\000\000\000\000\000\247\000\252\000\000\001\007\004\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\271?\252\000\255\000\000\001\007\005\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\255\000\260\000\000\001\007\006\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?\260\000\262\000\000\000\b\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?\262\000\265\000\000\000\b\001\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?\265\000\271\000\000\000\b\002\001\000\000\000\000\000\000\000\232\231\231\231\231\231\351?\000\000\000\000\000\000\000\000\271\000\275\000\000\000\b\003\001\000\000\000\000\000\000\000\232\231\231\231\231\231\271?\000\000\000\000\000\000\000\000\275\000\300\000\000\001\b\004\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\271?\300\000\303\000\000\001\b\005\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\303\000\306\000\000\001\b\006\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?\306\000\310\000\000\000\t\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?\310\000\313\000\000\000\t\001\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?\313\000\317\000\000\000\t\002\001\000\000\000\000\000\000\000\232\231\231\231\231\231\351?\000\000\000\000\000\000\000\000\317\000\323\000\000\000\t\003\001\000\000\000\000\000\000\000\232\231\231\231\231\231\271?\000\000\000\000\000\000\000\000\323\000\326\000\000\001\t\004\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\271?\326\000\331\000\000\001\t\005\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\331\000\334\000\000\001\t\006\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?\334\000\336\000\000\000\n\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?\336\000\341\000\000\000\n\001\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?\341\000\345\000\000\000\n\002\001\000\000\000\000\000\000\000\232\231\231\231\231\231\351?\000\000\000\000\000\000\000\000\345\000\351\000\000\000\n\003\001\000\000\000\000\000\000\000\232\231\231\231\231\231\271?\000\000\000\000\000\000\000\000\351\000\354\000\000\001\n\004\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\271?\354\000\357\000\000\001\n\005\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\357\000\362\000\000\001\n\006\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?\362\000\364\000\000\000\013\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?\364\000\367\000\000\000\013\001\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?\367\000\373\000\000\000\013\002\001\000\000\000\000\000\000\000\232\231\231\231\231\231\351?\000\000\000\000\000\000\000\000\373\000\377\000\000\000\013\003\001\000\000\000\000\000\000\000\232\231\231\231\231\231\271?\000\000\000\000\000\000\000\000\377\000\002\001\000\001\013\004\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\271?\002\001\005\001\000\001\013\005\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\005\001\b\001\000\001\013\006\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?\b\001\n\001\000\000\f\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?\n\001\r\001\000\000\f\001\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?\r\001\021\001\000\000\f\002\001\000\000\000\000\000\000\000\232\231\231\231\231\231\351?\000\000\000\000\000\000\000\000\021\001\025\001\000\000\f\003\001\000\000\000\000\000\000\000\232\231\231\231\231\231\271?\000\000\000\000\000\000\000\000\025\001\030\001\000\001\f\004\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\271?\030\001\033\001\000\001\f\005\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\033\001\036\001\000\001\f\006\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?\036\001 \001\000\000\r\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251? \001#\001\000\000\r\001\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?#\001'\001\000\000\r\002\001\000\000\000\000\000\000\000\232\231\231\231\231\231\351?\000\000\000\000\000\000\000\000'\001+\001\000\000\r\003\001\000\000\000\000\000\000\000\232\231\231\231\231\231\271?\000\000\000\000\000\000\000\000+\001.\001\000\001\r\004\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\271?.\0011\001\000\001\r\005\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\0001\0014\001\000\001\r\006\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?4\0016\001\000\000\016\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?6\0019\001\000\000\016\001\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?9\001=\001\000\000\016\002\001\000\000\000\000\000\000\000\232\231\231\231\231\231\351?\000\000\000\000\000\000\000\000=\001A\001\000\000\016\003\001\000\000\000\000\000\000\000\232\231\231\231\231\231\271?\000\000\000\000\000\000\000\000A\001D\001\000\001\016\004\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\271?D\001G\001\000\001\016\005\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000G\001J\001\000\001\016\006\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?J\001L\001\000\000\017\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?L\001O\001\000\000\017\001\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?O\001S\001\000\000\017\002\001\000\000\000\000\000\000\000\232\231\231\231\231\231\351?\000\000\000\000\000\000\000\000S\001W\001\000\000\017\003\001\000\000\000\000\000\000\000\232\231\231\231\231\231\271?\000\000\000\000\000\000\000\000W\001Z\001\000\001\017\004\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\271?Z\001]\001\000\001\017\005\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000]\001`\001\000\001\017\006\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?`\001b\001\000\000\020\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?b\001e\001\000\000\020\001\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\251?e\001i\001\000\000\020\002\001\000\000\000\000\000\000\000\232\231\231\231\231\231\351?\000\000\000\000\000\000\000\000i\001m\001\000\000\020\003\001\000\000\000\000\000\000\000\232\231\231\231\231\231\271?\000\000\000\000\000\000\000\000m\001p\001\000\001\020\004\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\232\231\231\231\231\231\271?p\001s\001\000\001\020\005\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000s\001v\001\000\001\020\006\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000v\001x\001\000\002\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000x\001z\001\000\002\001\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000z\001{\001\000\002\002\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000{\001}\001\000\002\003\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000}\001\177\001\000\002\004\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\177\001\200\001\000\002\005\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\200\001\200\001\000\002\006\000\001\000\000\000\000\000\000\000\232\231\231\231\231\231\251?\000\000\000\000\000\000\000\000\200\001\205\001\000\003\000\000\001\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\205\001\207\001\000\003\001\000\001\000\000\000\000\000\000\000\000\000\000\000\000\000\340?\000\000\000\000\000\000\000\000\207\001\214\001\000\003\002\000\001\000\000\000\000\000\000\000\232\231\231\231\231\231\271?\000\000\000\000\000\000\000\000\214\001\221\001\000\003\003\000\001\000\000\000\000\000\000\000\232\231\231\231\231\231\251?\000\000\000\000\000\000\000\000\221\001\225\001\000\003\004\000\001\000\000\000\000\000\000\000\315\314\314\314\314\314\334?\000\000\000\000\000\000\000\000\225\001\230\001\000\003\005\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\230\001\233\001\000\003\006\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\233\001\236\001\000\003\007\000\001\000\000\000\000\000\000\000\232\231\231\231\231\231\271?\000\000\000\000\000\000\000\000\236\001\241\001\000\004\000\000\001\000\000\000\000\000\000\000\232\231\231\231\231\231\311?\000\000\000\000\000\000\000\000\241\001\243\001\000\004\001\000\001\000\000\000\000\000\000\000\232\231\231\231\231\231\271?\000\000\000\000\000\000\000\000\243\001\247\001\000\004\002\000\001\000\000\000\000\000\000\000\232\231\231\231\231\231\311?\000\000\000\000\000\000\000\000\247\001\253\001\000\004\003\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\253\001\256\001\000\004\004\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\256\001\261\001\000\004\005\000\001\000\000\000\000\000\000\000333333\343?\000\000\000\000\000\000\000\000\261\001\264\001\001\005\000\000\001\000\000\000\000\000\000\000\232\231\231\231\231\231\371?\000\000\000\000\000\000\000\000\264\001\266\001\001\005\001\000\001\000\000\000\000\000\000\000\000\000\000\000\000\000\360?\000\000\000\000\000\000\000\000\266\001\270\001\001\005\002\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\000\270\001\272\001\000\004\006\000\001\000\000\000\000\000\000\000\000\000\000\000\000\000\370?\000\000\000\000\000\000\000\000\272\001\274\001\000\003\b\000\001\000\000\000\000\000\000\000\000\000\000\000\000\000\370?\000\000\000\000\000\000\000\000\274\001\276\001\000\003\t\000\001\000\000\000\000\000\000\000\000\000\000\000\000\000\370?\000\000\000\000\000\000\000\000\276\001\300\001\000\003\n"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.35, 4704

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.36,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.36,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.36:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.0
	.asciz	"m\000\000\000N\000\000\000\r\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.36, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.37,@object
	.section	.rodata.str1.1,"aMS",@progbits,1
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.37:
	.asciz	"/Users/xyz/Documents/Codex/2026-11-26/i-want-to-make-a-simulator/outputs/wanted-round/src/presentation_instances.rs"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.37, 116

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.38,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.38,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.38:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.37
	.asciz	"s\000\000\000\340\001\000\000\033\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.38, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.39,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.39,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.39:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.37
	.asciz	"s\000\000\000\017\002\000\000\031\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.39, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.40,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.40,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.40:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.37
	.asciz	"s\000\000\000\017\002\000\000(\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.40, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.41,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.41,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.41:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.37
	.asciz	"s\000\000\000\027\002\000\000X\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.41, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.42,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.42,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.42:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.37
	.asciz	"s\000\000\000\036\002\000\000K\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.42, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.43,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.43,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.43:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.37
	.asciz	"s\000\000\000 \002\000\0006\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.43, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.44,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.44,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.44:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.37
	.asciz	"s\000\000\000E\002\000\000X\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.44, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.45,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.45,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.45:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.37
	.asciz	"s\000\000\000K\002\000\000>\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.45, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.46,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.46,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.46:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.37
	.asciz	"s\000\000\000p\002\000\000\035\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.46, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.47,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.47,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.47:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.37
	.asciz	"s\000\000\000y\002\000\000'\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.47, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.48,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.48,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.48:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.37
	.asciz	"s\000\000\000y\002\000\0004\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.48, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.49,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.49,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.49:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.37
	.asciz	"s\000\000\000\206\002\000\000!\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.49, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.50,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.50,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.50:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.37
	.asciz	"s\000\000\000\206\002\000\000M\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.50, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.51,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.51,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.51:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.37
	.asciz	"s\000\000\000\214\002\000\000&\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.51, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.52,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.52,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.52:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.37
	.asciz	"s\000\000\000\223\002\000\000B\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.52, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.53,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.53,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.53:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.37
	.asciz	"s\000\000\000\255\002\000\000B\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.53, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.54,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.54,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.54:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.37
	.asciz	"s\000\000\000\270\002\000\0004\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.54, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.55,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.55,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.55:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.37
	.asciz	"s\000\000\000\240\002\000\000B\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.55, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.56,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.56,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.56:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.37
	.asciz	"s\000\000\000\305\002\000\000*\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.56, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.57,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.57,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.57:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.37
	.asciz	"s\000\000\000\307\002\000\0002\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.57, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.58,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.58,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.58:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.37
	.asciz	"s\000\000\000\325\002\000\000!\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.58, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.59,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.59,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.59:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.37
	.asciz	"s\000\000\000+\001\000\000!\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.59, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.60,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.60,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.60:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.37
	.asciz	"s\000\000\000<\001\000\000\t\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.60, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.61,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.61,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.61:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.37
	.asciz	"s\000\000\000F\001\000\000\"\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.61, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.62,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.62,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.62:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.37
	.asciz	"s\000\000\000\222\001\000\000\t\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.62, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.63,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.63,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.63:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.37
	.asciz	"s\000\000\000\310\001\000\000-\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.63, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.64,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.64,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.64:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.37
	.asciz	"s\000\000\000\367\001\000\000!\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.64, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.65,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.65,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.65:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.37
	.asciz	"s\000\000\000\344\001\000\000-\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.65, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.66,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.66,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.66:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.37
	.asciz	"s\000\000\000\345\001\000\000\t\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.66, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.67,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.67,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.67:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.37
	.asciz	"s\000\000\000J\001\000\000-\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.67, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.68,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.68,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.68:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.37
	.asciz	"s\000\000\000\177\001\000\000*\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.68, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.69,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.69,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.69:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.37
	.asciz	"s\000\000\000\032\001\000\000-\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.69, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.70,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.70,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.70:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.37
	.asciz	"s\000\000\000\036\001\000\000\021\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.70, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.71,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.71,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.71:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.37
	.asciz	"s\000\000\000\205\001\000\000*\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.71, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.72,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.72,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.72:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.0
	.asciz	"m\000\000\000\211\001\000\000-\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.72, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.73,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.73,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.73:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.0
	.asciz	"m\000\000\000\225\001\000\000\031\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.73, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.74,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.74,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.74:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.0
	.asciz	"m\000\000\000\237\001\000\000G\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.74, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.75,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.75,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.75:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.0
	.asciz	"m\000\000\000\252\001\000\000\"\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.75, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.76,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.76,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.76:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.0
	.asciz	"m\000\000\000\266\001\000\000.\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.76, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.77,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.77,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.77:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.0
	.asciz	"m\000\000\000\275\001\000\000\027\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.77, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.78,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.78,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.78:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.0
	.asciz	"m\000\000\000\275\001\000\000\t\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.78, 16

	.type	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.79,@object
	.section	.rodata..Lanon.93d6ff7eaa80771c1d08b368c350d3cc.79,"a",@progbits
	.p2align	2, 0x0
.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.79:
	.word	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.0
	.asciz	"m\000\000\000\277\001\000\000\016\000\000"
	.size	.Lanon.93d6ff7eaa80771c1d08b368c350d3cc.79, 16

	.ident	"rustc version 1.97.0-nightly (8ea53bcd7 2026-07-08) (1.97.0.0)"
	.section	".note.GNU-stack","",@progbits
