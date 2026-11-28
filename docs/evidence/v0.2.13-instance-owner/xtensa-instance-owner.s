	.file	"wanted_instance_owner_check.a63c511a471f863c-cgu.0"
	.literal_position
	.literal .LCPI0_0, 33912
	.literal .LCPI0_1, 33926
	.literal .LCPI0_2, 24576
	.literal .LCPI0_3, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.25
	.literal .LCPI0_4, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.24
	.literal .LCPI0_5, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.26
	.literal .LCPI0_6, _RNvNtCsl0oeNk2RCTH_4core6result13unwrap_failed
	.literal .LCPI0_7, 33924
	.literal .LCPI0_8, 33916
	.literal .LCPI0_9, 58472
	.literal .LCPI0_10, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.23
	.literal .LCPI0_11, _RNvNtNtCsl0oeNk2RCTH_4core5slice5index16slice_index_fail
	.literal .LCPI0_12, 25249
	.literal .LCPI0_13, 25212
	.literal .LCPI0_14, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.22
	.literal .LCPI0_15, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.text
	.section	.text._RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E10referencedCsegRPBNWAOX8_27wanted_instance_owner_check,"ax",@progbits
	.p2align	2
	.type	_RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E10referencedCsegRPBNWAOX8_27wanted_instance_owner_check,@function
_RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E10referencedCsegRPBNWAOX8_27wanted_instance_owner_check:
	entry	a1, 48
	mov.n	a8, a2
	movi.n	a9, 0
	l32r	a10, .LCPI0_0
	l32r	a11, .LCPI0_1
	j	.LBB0_2
.LBB0_1:
	addi	a9, a9, 32
	l32r	a12, .LCPI0_2
	bne	a9, a12, .LBB0_2
	j	.LBB0_25
.LBB0_2:
	add.n	a13, a8, a9
	add.n	a12, a13, a11
	l8ui	a12, a12, 0
	beqi	a12, 2, .LBB0_1
	add.n	a12, a13, a10
	l32i.n	a12, a12, 0
	bne	a12, a3, .LBB0_1
	l32r	a9, .LCPI0_1
	add.n	a9, a13, a9
	l8ui	a9, a9, 0
	bnei	a9, 2, .LBB0_5
	j	.LBB0_24
.LBB0_5:
	l32r	a9, .LCPI0_9
	add.n	a9, a8, a9
	l32i.n	a11, a9, 0
	movi.n	a9, 17
	bltu	a11, a9, .LBB0_6
	j	.LBB0_23
.LBB0_6:
	movi.n	a2, 0
	beqz	a11, .LBB0_22
	l32r	a9, .LCPI0_8
	add.n	a9, a13, a9
	l32i.n	a12, a9, 0
	movi	a9, 576
	mull	a10, a11, a9
	beqz	a12, .LBB0_16
	l32r	a11, .LCPI0_7
	add.n	a11, a13, a11
	l8ui	a7, a11, 0
	l32r	a11, .LCPI0_12
	add.n	a8, a8, a11
	movi	a11, -565
	movi	a14, -569
	movi	a15, -576
	movi.n	a13, 1
	movi	a6, 255
	and	a7, a7, a6
	j	.LBB0_10
.LBB0_9:
	add.n	a10, a10, a15
	add.n	a8, a8, a9
	beqz	a10, .LBB0_22
.LBB0_10:
	add.n	a6, a8, a11
	l32i.n	a6, a6, 0
	add.n	a5, a8, a14
	l32i.n	a5, a5, 0
	and	a6, a5, a6
	beqi	a6, -1, .LBB0_9
	addi	a6, a8, -41
	l32i.n	a6, a6, 0
	bnei	a6, 1, .LBB0_13
	addi	a6, a8, -37
	l32i.n	a6, a6, 0
	beq	a6, a3, .LBB0_21
.LBB0_13:
	addi	a6, a8, -33
	l8ui	a6, a6, 0
	bnei	a6, 2, .LBB0_9
	l8ui	a6, a8, 0
	bne	a6, a7, .LBB0_9
	addi	a6, a8, -13
	l32i.n	a6, a6, 0
	bne	a6, a12, .LBB0_9
	j	.LBB0_21
.LBB0_16:
	l32r	a11, .LCPI0_13
	add.n	a8, a8, a11
	movi	a11, -528
	movi	a12, -532
	movi	a14, -576
	movi.n	a13, 1
	j	.LBB0_18
.LBB0_17:
	add.n	a10, a10, a14
	add.n	a8, a8, a9
	beqz	a10, .LBB0_22
.LBB0_18:
	add.n	a15, a8, a11
	l32i.n	a15, a15, 0
	add.n	a7, a8, a12
	l32i.n	a7, a7, 0
	and	a15, a7, a15
	beqi	a15, -1, .LBB0_17
	addi	a15, a8, -4
	l32i.n	a15, a15, 0
	bnei	a15, 1, .LBB0_17
	l32i.n	a15, a8, 0
	bne	a15, a3, .LBB0_17
.LBB0_21:
	mov.n	a2, a13
	retw.n
.LBB0_22:
	retw.n
.LBB0_23:
	movi.n	a10, 0
	movi.n	a12, 16
	l32r	a13, .LCPI0_10
	l32r	a8, .LCPI0_11
	callx8	a8
.LBB0_24:
	l32r	a10, .LCPI0_14
	l32r	a8, .LCPI0_15
	callx8	a8
.LBB0_25:
	movi.n	a8, 5
	s8i	a8, a1, 3
	l32r	a10, .LCPI0_3
	movi.n	a11, 12
	addi	a12, a1, 3
	l32r	a13, .LCPI0_4
	l32r	a14, .LCPI0_5
	l32r	a8, .LCPI0_6
	callx8	a8
.Lfunc_end0:
	.size	_RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E10referencedCsegRPBNWAOX8_27wanted_instance_owner_check, .Lfunc_end0-_RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E10referencedCsegRPBNWAOX8_27wanted_instance_owner_check

	.literal_position
	.literal .LCPI1_0, 33912
	.literal .LCPI1_1, 33926
	.literal .LCPI1_2, 24576
	.literal .LCPI1_3, 33924
	.literal .LCPI1_4, 58480
	.literal .LCPI1_5, 58472
	.literal .LCPI1_6, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.27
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
	.literal .LCPI1_85, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.31
	.literal .LCPI1_86, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.section	.text._RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E10referencedCsegRPBNWAOX8_27wanted_instance_owner_check,"ax",@progbits
	.section	.text._RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12begin_signalCsegRPBNWAOX8_27wanted_instance_owner_check,"ax",@progbits
	.p2align	2
	.type	_RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12begin_signalCsegRPBNWAOX8_27wanted_instance_owner_check,@function
_RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12begin_signalCsegRPBNWAOX8_27wanted_instance_owner_check:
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
	.size	_RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12begin_signalCsegRPBNWAOX8_27wanted_instance_owner_check, .Lfunc_end1-_RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12begin_signalCsegRPBNWAOX8_27wanted_instance_owner_check

	.literal_position
	.literal .LCPI2_0, 33912
	.literal .LCPI2_1, 33926
	.literal .LCPI2_2, 24576
	.literal .LCPI2_3, 33924
	.literal .LCPI2_4, 19980
	.literal .LCPI2_5, 19976
	.literal .LCPI2_6, 33920
	.literal .LCPI2_7, 65535
	.literal .LCPI2_8, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.38
	.literal .LCPI2_9, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI2_10, 13832
	.literal .LCPI2_11, __gtdf2
	.literal .LCPI2_12, 33925
	.literal .LCPI2_13, _RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12signal_childCsegRPBNWAOX8_27wanted_instance_owner_check
	.literal .LCPI2_14, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.37
	.literal .LCPI2_15, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI2_16, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.32
	.literal .LCPI2_17, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.section	.text._RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12begin_signalCsegRPBNWAOX8_27wanted_instance_owner_check,"ax",@progbits
	.section	.text._RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12finish_entryCsegRPBNWAOX8_27wanted_instance_owner_check,"ax",@progbits
	.p2align	2
	.type	_RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12finish_entryCsegRPBNWAOX8_27wanted_instance_owner_check,@function
_RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12finish_entryCsegRPBNWAOX8_27wanted_instance_owner_check:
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
	.size	_RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12finish_entryCsegRPBNWAOX8_27wanted_instance_owner_check, .Lfunc_end2-_RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12finish_entryCsegRPBNWAOX8_27wanted_instance_owner_check

	.literal_position
	.literal .LCPI3_0, 58480
	.literal .LCPI3_1, 58472
	.literal .LCPI3_2, 33912
	.literal .LCPI3_3, 33926
	.literal .LCPI3_4, 24576
	.literal .LCPI3_5, 33924
	.literal .LCPI3_6, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.34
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
	.literal .LCPI3_84, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.33
	.literal .LCPI3_85, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.section	.text._RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12finish_entryCsegRPBNWAOX8_27wanted_instance_owner_check,"ax",@progbits
	.section	.text._RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12signal_childCsegRPBNWAOX8_27wanted_instance_owner_check,"ax",@progbits
	.p2align	2
	.type	_RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12signal_childCsegRPBNWAOX8_27wanted_instance_owner_check,@function
_RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12signal_childCsegRPBNWAOX8_27wanted_instance_owner_check:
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
	.size	_RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12signal_childCsegRPBNWAOX8_27wanted_instance_owner_check, .Lfunc_end3-_RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12signal_childCsegRPBNWAOX8_27wanted_instance_owner_check

	.literal_position
	.literal .LCPI4_0, 13824
	.section	.text._RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12signal_childCsegRPBNWAOX8_27wanted_instance_owner_check,"ax",@progbits
	.section	.text._RNvMs1_NtCsjJ35ykBksse_12wanted_round7win_keyINtB5_4KeysKj40_Kjc0_E7releaseCsegRPBNWAOX8_27wanted_instance_owner_check,"ax",@progbits
	.p2align	2
	.type	_RNvMs1_NtCsjJ35ykBksse_12wanted_round7win_keyINtB5_4KeysKj40_Kjc0_E7releaseCsegRPBNWAOX8_27wanted_instance_owner_check,@function
_RNvMs1_NtCsjJ35ykBksse_12wanted_round7win_keyINtB5_4KeysKj40_Kjc0_E7releaseCsegRPBNWAOX8_27wanted_instance_owner_check:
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
	.size	_RNvMs1_NtCsjJ35ykBksse_12wanted_round7win_keyINtB5_4KeysKj40_Kjc0_E7releaseCsegRPBNWAOX8_27wanted_instance_owner_check, .Lfunc_end4-_RNvMs1_NtCsjJ35ykBksse_12wanted_round7win_keyINtB5_4KeysKj40_Kjc0_E7releaseCsegRPBNWAOX8_27wanted_instance_owner_check

	.literal_position
	.literal .LCPI5_0, .Lswitch.table._RNvXs1g_NtCsl0oeNk2RCTH_4core3fmtRNtNtCsjJ35ykBksse_12wanted_round7win_key5ErrorNtB6_5Debug3fmtCsegRPBNWAOX8_27wanted_instance_owner_check.56
	.literal .LCPI5_1, .Lswitch.table._RNvXs1g_NtCsl0oeNk2RCTH_4core3fmtRNtNtCsjJ35ykBksse_12wanted_round7win_key5ErrorNtB6_5Debug3fmtCsegRPBNWAOX8_27wanted_instance_owner_check
	.literal .LCPI5_2, _RNvMsa_NtCsl0oeNk2RCTH_4core3fmtNtB5_9Formatter9write_str
	.section	.text._RNvMs1_NtCsjJ35ykBksse_12wanted_round7win_keyINtB5_4KeysKj40_Kjc0_E7releaseCsegRPBNWAOX8_27wanted_instance_owner_check,"ax",@progbits
	.section	.text._RNvXs1g_NtCsl0oeNk2RCTH_4core3fmtRNtNtCsjJ35ykBksse_12wanted_round7win_key5ErrorNtB6_5Debug3fmtCsegRPBNWAOX8_27wanted_instance_owner_check,"ax",@progbits
	.p2align	2
	.type	_RNvXs1g_NtCsl0oeNk2RCTH_4core3fmtRNtNtCsjJ35ykBksse_12wanted_round7win_key5ErrorNtB6_5Debug3fmtCsegRPBNWAOX8_27wanted_instance_owner_check,@function
_RNvXs1g_NtCsl0oeNk2RCTH_4core3fmtRNtNtCsjJ35ykBksse_12wanted_round7win_key5ErrorNtB6_5Debug3fmtCsegRPBNWAOX8_27wanted_instance_owner_check:
	entry	a1, 32
	mov.n	a10, a3
	l32i.n	a8, a2, 0
	l8ui	a8, a8, 0
	l32r	a9, .LCPI5_0
	addx4	a9, a8, a9
	l32i.n	a11, a9, 0
	l32r	a9, .LCPI5_1
	addx4	a8, a8, a9
	l32i.n	a12, a8, 0
	l32r	a8, .LCPI5_2
	callx8	a8
	mov.n	a2, a10
	retw.n
.Lfunc_end5:
	.size	_RNvXs1g_NtCsl0oeNk2RCTH_4core3fmtRNtNtCsjJ35ykBksse_12wanted_round7win_key5ErrorNtB6_5Debug3fmtCsegRPBNWAOX8_27wanted_instance_owner_check, .Lfunc_end5-_RNvXs1g_NtCsl0oeNk2RCTH_4core3fmtRNtNtCsjJ35ykBksse_12wanted_round7win_key5ErrorNtB6_5Debug3fmtCsegRPBNWAOX8_27wanted_instance_owner_check

	.literal_position
	.literal .LCPI6_0, .LJTI6_0
	.literal .LCPI6_1, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.50
	.literal .LCPI6_2, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.49
	.literal .LCPI6_3, _RNvMsa_NtCsl0oeNk2RCTH_4core3fmtNtB5_9Formatter25debug_tuple_field1_finish
	.literal .LCPI6_4, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.48
	.literal .LCPI6_5, _RNvMsa_NtCsl0oeNk2RCTH_4core3fmtNtB5_9Formatter9write_str
	.literal .LCPI6_6, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.47
	.literal .LCPI6_7, _RNvMsa_NtCsl0oeNk2RCTH_4core3fmtNtB5_9Formatter9write_str
	.literal .LCPI6_8, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.46
	.literal .LCPI6_9, _RNvMsa_NtCsl0oeNk2RCTH_4core3fmtNtB5_9Formatter9write_str
	.literal .LCPI6_10, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.45
	.literal .LCPI6_11, _RNvMsa_NtCsl0oeNk2RCTH_4core3fmtNtB5_9Formatter9write_str
	.literal .LCPI6_12, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.42
	.literal .LCPI6_13, _RNvMsa_NtCsl0oeNk2RCTH_4core3fmtNtB5_9Formatter9write_str
	.literal .LCPI6_14, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.43
	.literal .LCPI6_15, _RNvMsa_NtCsl0oeNk2RCTH_4core3fmtNtB5_9Formatter9write_str
	.section	.text._RNvXs1g_NtCsl0oeNk2RCTH_4core3fmtRNtNtCsjJ35ykBksse_12wanted_round7win_key5ErrorNtB6_5Debug3fmtCsegRPBNWAOX8_27wanted_instance_owner_check,"ax",@progbits
	.section	.text._RNvXsR_NtCsjJ35ykBksse_12wanted_round22presentation_instancesNtB5_5ErrorNtNtCsl0oeNk2RCTH_4core3fmt5Debug3fmt,"ax",@progbits
	.p2align	2
	.type	_RNvXsR_NtCsjJ35ykBksse_12wanted_round22presentation_instancesNtB5_5ErrorNtNtCsl0oeNk2RCTH_4core3fmt5Debug3fmt,@function
_RNvXsR_NtCsjJ35ykBksse_12wanted_round22presentation_instancesNtB5_5ErrorNtNtCsl0oeNk2RCTH_4core3fmt5Debug3fmt:
	entry	a1, 48
	mov.n	a10, a3
	l8ui	a8, a2, 0
	movi.n	a9, 2
	bgeu	a9, a8, .LBB6_2
	addi	a8, a8, -3
	j	.LBB6_3
.LBB6_2:
	movi.n	a8, 6
.LBB6_3:
	movi	a9, 255
	and	a8, a8, a9
	l32r	a9, .LCPI6_0
	addx4	a8, a8, a9
	l32i.n	a8, a8, 0
	jx	a8
.LBB6_4:
	l32r	a11, .LCPI6_14
	movi.n	a12, 5
	l32r	a8, .LCPI6_15
	callx8	a8
	mov.n	a2, a10
	retw.n
.LBB6_5:
	l32r	a11, .LCPI6_6
	movi.n	a12, 5
	l32r	a8, .LCPI6_7
	callx8	a8
	mov.n	a2, a10
	retw.n
.LBB6_6:
	l32r	a11, .LCPI6_10
	movi.n	a12, 5
	l32r	a8, .LCPI6_11
	callx8	a8
	mov.n	a2, a10
	retw.n
.LBB6_7:
	l32r	a11, .LCPI6_8
	movi.n	a12, 9
	l32r	a8, .LCPI6_9
	callx8	a8
	mov.n	a2, a10
	retw.n
.LBB6_8:
	l32r	a11, .LCPI6_12
	movi.n	a12, 8
	l32r	a8, .LCPI6_13
	callx8	a8
	mov.n	a2, a10
	retw.n
.LBB6_9:
	l32r	a11, .LCPI6_4
	movi.n	a12, 10
	l32r	a8, .LCPI6_5
	callx8	a8
	mov.n	a2, a10
	retw.n
.LBB6_10:
	s32i.n	a2, a1, 0
	l32r	a11, .LCPI6_1
	movi.n	a12, 3
	addi	a13, a1, 0
	l32r	a14, .LCPI6_2
	l32r	a8, .LCPI6_3
	callx8	a8
	mov.n	a2, a10
	retw.n
.Lfunc_end6:
	.size	_RNvXsR_NtCsjJ35ykBksse_12wanted_round22presentation_instancesNtB5_5ErrorNtNtCsl0oeNk2RCTH_4core3fmt5Debug3fmt, .Lfunc_end6-_RNvXsR_NtCsjJ35ykBksse_12wanted_round22presentation_instancesNtB5_5ErrorNtNtCsl0oeNk2RCTH_4core3fmt5Debug3fmt
	.section	.rodata._RNvXsR_NtCsjJ35ykBksse_12wanted_round22presentation_instancesNtB5_5ErrorNtNtCsl0oeNk2RCTH_4core3fmt5Debug3fmt,"a",@progbits
	.p2align	2, 0x0
.LJTI6_0:
	.word	.LBB6_4
	.word	.LBB6_8
	.word	.LBB6_6
	.word	.LBB6_7
	.word	.LBB6_5
	.word	.LBB6_9
	.word	.LBB6_10

	.literal_position
	.literal .LCPI7_0, 360224
	.section	.rodata._RNvXsR_NtCsjJ35ykBksse_12wanted_round22presentation_instancesNtB5_5ErrorNtNtCsl0oeNk2RCTH_4core3fmt5Debug3fmt,"a",@progbits
	.section	.text.wanted_current_lines_bytes,"ax",@progbits
	.global	wanted_current_lines_bytes
	.p2align	2
	.type	wanted_current_lines_bytes,@function
wanted_current_lines_bytes:
	entry	a1, 32
	l32r	a2, .LCPI7_0
	retw.n
.Lfunc_end7:
	.size	wanted_current_lines_bytes, .Lfunc_end7-wanted_current_lines_bytes

	.literal_position
	.literal .LCPI8_0, 65936
	.section	.text.wanted_current_lines_bytes,"ax",@progbits
	.section	.text.wanted_current_symbols_bytes,"ax",@progbits
	.global	wanted_current_symbols_bytes
	.p2align	2
	.type	wanted_current_symbols_bytes,@function
wanted_current_symbols_bytes:
	entry	a1, 32
	l32r	a2, .LCPI8_0
	retw.n
.Lfunc_end8:
	.size	wanted_current_symbols_bytes, .Lfunc_end8-wanted_current_symbols_bytes

	.literal_position
	.literal .LCPI9_0, 298784
	.section	.text.wanted_current_symbols_bytes,"ax",@progbits
	.section	.text.wanted_current_texts_bytes,"ax",@progbits
	.global	wanted_current_texts_bytes
	.p2align	2
	.type	wanted_current_texts_bytes,@function
wanted_current_texts_bytes:
	entry	a1, 32
	l32r	a2, .LCPI9_0
	retw.n
.Lfunc_end9:
	.size	wanted_current_texts_bytes, .Lfunc_end9-wanted_current_texts_bytes

	.section	.text.wanted_current_timer_cursor_bytes,"ax",@progbits
	.global	wanted_current_timer_cursor_bytes
	.p2align	2
	.type	wanted_current_timer_cursor_bytes,@function
wanted_current_timer_cursor_bytes:
	entry	a1, 32
	movi.n	a2, 32
	retw.n
.Lfunc_end10:
	.size	wanted_current_timer_cursor_bytes, .Lfunc_end10-wanted_current_timer_cursor_bytes

	.literal_position
	.literal .LCPI11_0, 12880
	.section	.text.wanted_current_timer_cursor_bytes,"ax",@progbits
	.section	.text.wanted_current_timers_bytes,"ax",@progbits
	.global	wanted_current_timers_bytes
	.p2align	2
	.type	wanted_current_timers_bytes,@function
wanted_current_timers_bytes:
	entry	a1, 32
	l32r	a2, .LCPI11_0
	retw.n
.Lfunc_end11:
	.size	wanted_current_timers_bytes, .Lfunc_end11-wanted_current_timers_bytes

	.literal_position
	.literal .LCPI12_0, 58488
	.section	.text.wanted_current_timers_bytes,"ax",@progbits
	.section	.text.wanted_instances_bytes,"ax",@progbits
	.global	wanted_instances_bytes
	.p2align	2
	.type	wanted_instances_bytes,@function
wanted_instances_bytes:
	entry	a1, 32
	l32r	a2, .LCPI12_0
	retw.n
.Lfunc_end12:
	.size	wanted_instances_bytes, .Lfunc_end12-wanted_instances_bytes

	.literal_position
	.literal .LCPI13_0, 19980
	.literal .LCPI13_1, 19976
	.literal .LCPI13_2, 58480
	.literal .LCPI13_3, 58472
	.literal .LCPI13_4, 33926
	.literal .LCPI13_5, 33924
	.literal .LCPI13_6, 33916
	.literal .LCPI13_7, 24576
	.literal .LCPI13_8, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.27
	.literal .LCPI13_9, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI13_10, 25196
	.literal .LCPI13_11, 25192
	.literal .LCPI13_12, 25180
	.literal .LCPI13_13, 25176
	.literal .LCPI13_14, 25164
	.literal .LCPI13_15, 25160
	.literal .LCPI13_16, 25148
	.literal .LCPI13_17, 25144
	.literal .LCPI13_18, 25132
	.literal .LCPI13_19, 25128
	.literal .LCPI13_20, 25116
	.literal .LCPI13_21, 25112
	.literal .LCPI13_22, 25100
	.literal .LCPI13_23, 25096
	.literal .LCPI13_24, 25084
	.literal .LCPI13_25, 25080
	.literal .LCPI13_26, 25068
	.literal .LCPI13_27, 25064
	.literal .LCPI13_28, 25052
	.literal .LCPI13_29, 25048
	.literal .LCPI13_30, 25036
	.literal .LCPI13_31, 25032
	.literal .LCPI13_32, 25020
	.literal .LCPI13_33, 25016
	.literal .LCPI13_34, 25004
	.literal .LCPI13_35, 25000
	.literal .LCPI13_36, 24988
	.literal .LCPI13_37, 24984
	.literal .LCPI13_38, 24972
	.literal .LCPI13_39, 24968
	.literal .LCPI13_40, 24956
	.literal .LCPI13_41, 24952
	.literal .LCPI13_42, 24940
	.literal .LCPI13_43, 24936
	.literal .LCPI13_44, 24924
	.literal .LCPI13_45, 24920
	.literal .LCPI13_46, 24908
	.literal .LCPI13_47, 24904
	.literal .LCPI13_48, 24892
	.literal .LCPI13_49, 24888
	.literal .LCPI13_50, 24876
	.literal .LCPI13_51, 24872
	.literal .LCPI13_52, 24860
	.literal .LCPI13_53, 24856
	.literal .LCPI13_54, 24844
	.literal .LCPI13_55, 24840
	.literal .LCPI13_56, 24828
	.literal .LCPI13_57, 24824
	.literal .LCPI13_58, 24812
	.literal .LCPI13_59, 24808
	.literal .LCPI13_60, 24796
	.literal .LCPI13_61, 24792
	.literal .LCPI13_62, 24780
	.literal .LCPI13_63, 24776
	.literal .LCPI13_64, 24764
	.literal .LCPI13_65, 24760
	.literal .LCPI13_66, 24748
	.literal .LCPI13_67, 24744
	.literal .LCPI13_68, 24732
	.literal .LCPI13_69, 24728
	.literal .LCPI13_70, 24716
	.literal .LCPI13_71, 24712
	.literal .LCPI13_72, 24700
	.literal .LCPI13_73, 24696
	.literal .LCPI13_74, 24684
	.literal .LCPI13_75, 24680
	.literal .LCPI13_76, 25250
	.literal .LCPI13_77, 25249
	.literal .LCPI13_78, 25248
	.literal .LCPI13_79, 25244
	.literal .LCPI13_80, 25240
	.literal .LCPI13_81, 25236
	.literal .LCPI13_82, 25232
	.literal .LCPI13_83, 25216
	.literal .LCPI13_84, 25208
	.section	.text.wanted_instances_bytes,"ax",@progbits
	.section	.text.wanted_instances_clear,"ax",@progbits
	.global	wanted_instances_clear
	.p2align	2
	.type	wanted_instances_clear,@function
wanted_instances_clear:
	entry	a1, 48
	movi	a8, 255
	and	a11, a3, a8
	movi.n	a8, 0
	movi	a9, 146
	bltu	a9, a11, .LBB13_13
	_slli	a9, a11, 5
	add.n	a9, a2, a9
	l32r	a10, .LCPI13_0
	add.n	a10, a9, a10
	l32i.n	a10, a10, 0
	l32r	a12, .LCPI13_1
	add.n	a12, a9, a12
	l32i.n	a9, a12, 0
	and	a9, a9, a10
	beqi	a9, -1, .LBB13_13
	l32r	a9, .LCPI13_3
	add.n	a9, a2, a9
	l32i.n	a10, a9, 0
	beqi	a10, 16, .LBB13_13
	s32i.n	a3, a1, 0
	l32r	a13, .LCPI13_2
	add.n	a13, a2, a13
	l32i.n	a3, a13, 0
	bnei	a3, -1, .LBB13_4
	j	.LBB13_16
.LBB13_4:
	l32i.n	a8, a12, 24
	movi.n	a12, 0
	l32r	a13, .LCPI13_4
	l32r	a14, .LCPI13_7
	movi.n	a7, 1
	mov.n	a6, a12
	mov.n	a15, a12
	j	.LBB13_7
.LBB13_5:
	add.n	a15, a4, a15
.LBB13_6:
	addi	a6, a6, 32
	beq	a6, a14, .LBB13_11
.LBB13_7:
	add.n	a5, a2, a6
	add.n	a4, a5, a13
	l8ui	a4, a4, 0
	beqi	a4, 2, .LBB13_6
	l32r	a4, .LCPI13_5
	add.n	a4, a5, a4
	l8ui	a9, a4, 0
	mov.n	a4, a12
	bne	a9, a11, .LBB13_5
	l32r	a9, .LCPI13_6
	add.n	a9, a5, a9
	l32i.n	a9, a9, 0
	mov.n	a4, a7
	beq	a9, a8, .LBB13_5
	mov.n	a4, a12
	j	.LBB13_5
.LBB13_11:
	movi.n	a8, 32
	bgeu	a8, a15, .LBB13_14
	movi.n	a8, 0
.LBB13_13:
	mov.n	a2, a8
	retw.n
.LBB13_14:
	l32r	a8, .LCPI13_2
	add.n	a8, a2, a8
	addi.n	a9, a3, 1
	s32i.n	a9, a8, 0
	bltui	a10, 16, .LBB13_15
	j	.LBB13_17
.LBB13_15:
	movi	a8, 576
	mull	a8, a10, a8
	add.n	a10, a2, a8
	l32r	a8, .LCPI13_10
	add.n	a8, a10, a8
	movi.n	a11, 0
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_11
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_12
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_13
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_14
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_15
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_16
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_17
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_18
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_19
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_20
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_21
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_22
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_23
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_24
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_25
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_26
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_27
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_28
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_29
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_30
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_31
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_32
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_33
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_34
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_35
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_36
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_37
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_38
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_39
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_40
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_41
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_42
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_43
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_44
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_45
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_46
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_47
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_48
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_49
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_50
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_51
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_52
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_53
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_54
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_55
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_56
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_57
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_58
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_59
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_60
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_61
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_62
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_63
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_64
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_65
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_66
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_67
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_68
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_69
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_70
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_71
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_72
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_73
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_74
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_75
	add.n	a8, a10, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI13_76
	add.n	a8, a10, a8
	s8i	a11, a8, 0
	l32r	a8, .LCPI13_77
	add.n	a9, a10, a8
	l32i.n	a8, a1, 0
	s8i	a8, a9, 0
	l32r	a8, .LCPI13_78
	add.n	a9, a10, a8
	movi.n	a8, 1
	s8i	a8, a9, 0
	l32r	a9, .LCPI13_79
	add.n	a9, a10, a9
	s32i.n	a11, a9, 0
	l32r	a9, .LCPI13_80
	add.n	a9, a10, a9
	s32i.n	a11, a9, 0
	l32r	a9, .LCPI13_81
	add.n	a9, a10, a9
	s32i.n	a11, a9, 0
	l32r	a9, .LCPI13_82
	add.n	a9, a10, a9
	s32i.n	a3, a9, 0
	l32r	a9, .LCPI13_83
	add.n	a9, a10, a9
	movi.n	a12, 2
	s8i	a12, a9, 0
	l32r	a9, .LCPI13_84
	add.n	a9, a10, a9
	s32i.n	a11, a9, 0
	l32r	a9, .LCPI13_3
	add.n	a9, a2, a9
	l32i.n	a10, a9, 0
	addi.n	a10, a10, 1
	s32i.n	a10, a9, 0
.LBB13_16:
	mov.n	a2, a8
	retw.n
.LBB13_17:
	movi.n	a11, 16
	l32r	a12, .LCPI13_8
	l32r	a8, .LCPI13_9
	callx8	a8
.Lfunc_end13:
	.size	wanted_instances_clear, .Lfunc_end13-wanted_instances_clear

	.literal_position
	.literal .LCPI14_0, 19980
	.literal .LCPI14_1, 19976
	.literal .LCPI14_2, 58480
	.literal .LCPI14_3, 58472
	.literal .LCPI14_4, 33926
	.literal .LCPI14_5, 24576
	.literal .LCPI14_6, 58476
	.literal .LCPI14_7, memcmp
	.literal .LCPI14_8, 13824
	.literal .LCPI14_9, 13828
	.literal .LCPI14_10, memcpy
	.literal .LCPI14_11, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.27
	.literal .LCPI14_12, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI14_13, 25228
	.literal .LCPI14_14, 25224
	.literal .LCPI14_15, 25196
	.literal .LCPI14_16, 25192
	.literal .LCPI14_17, 25180
	.literal .LCPI14_18, 25176
	.literal .LCPI14_19, 25164
	.literal .LCPI14_20, 25160
	.literal .LCPI14_21, 25148
	.literal .LCPI14_22, 25144
	.literal .LCPI14_23, 25132
	.literal .LCPI14_24, 25128
	.literal .LCPI14_25, 25116
	.literal .LCPI14_26, 25112
	.literal .LCPI14_27, 25100
	.literal .LCPI14_28, 25096
	.literal .LCPI14_29, 25084
	.literal .LCPI14_30, 25080
	.literal .LCPI14_31, 25068
	.literal .LCPI14_32, 25064
	.literal .LCPI14_33, 25052
	.literal .LCPI14_34, 25048
	.literal .LCPI14_35, 25036
	.literal .LCPI14_36, 25032
	.literal .LCPI14_37, 25020
	.literal .LCPI14_38, 25016
	.literal .LCPI14_39, 25004
	.literal .LCPI14_40, 25000
	.literal .LCPI14_41, 24988
	.literal .LCPI14_42, 24984
	.literal .LCPI14_43, 24972
	.literal .LCPI14_44, 24968
	.literal .LCPI14_45, 24956
	.literal .LCPI14_46, 24952
	.literal .LCPI14_47, 24940
	.literal .LCPI14_48, 24936
	.literal .LCPI14_49, 24924
	.literal .LCPI14_50, 24920
	.literal .LCPI14_51, 24908
	.literal .LCPI14_52, 24904
	.literal .LCPI14_53, 24892
	.literal .LCPI14_54, 24888
	.literal .LCPI14_55, 24876
	.literal .LCPI14_56, 24872
	.literal .LCPI14_57, 24860
	.literal .LCPI14_58, 24856
	.literal .LCPI14_59, 24844
	.literal .LCPI14_60, 24840
	.literal .LCPI14_61, 24828
	.literal .LCPI14_62, 24824
	.literal .LCPI14_63, 24812
	.literal .LCPI14_64, 24808
	.literal .LCPI14_65, 24796
	.literal .LCPI14_66, 24792
	.literal .LCPI14_67, 24780
	.literal .LCPI14_68, 24776
	.literal .LCPI14_69, 24764
	.literal .LCPI14_70, 24760
	.literal .LCPI14_71, 24748
	.literal .LCPI14_72, 24744
	.literal .LCPI14_73, 24732
	.literal .LCPI14_74, 24728
	.literal .LCPI14_75, 24716
	.literal .LCPI14_76, 24712
	.literal .LCPI14_77, 24700
	.literal .LCPI14_78, 24696
	.literal .LCPI14_79, 24692
	.literal .LCPI14_80, 24688
	.literal .LCPI14_81, 24684
	.literal .LCPI14_82, 24680
	.literal .LCPI14_83, 25250
	.literal .LCPI14_84, 25249
	.literal .LCPI14_85, 25248
	.literal .LCPI14_86, 25244
	.literal .LCPI14_87, 25240
	.literal .LCPI14_88, 25236
	.literal .LCPI14_89, 25232
	.literal .LCPI14_90, 25218
	.literal .LCPI14_91, 25217
	.literal .LCPI14_92, 25216
	.literal .LCPI14_93, 25208
	.section	.text.wanted_instances_clear,"ax",@progbits
	.section	.text.wanted_instances_create,"ax",@progbits
	.global	wanted_instances_create
	.p2align	2
	.type	wanted_instances_create,@function
wanted_instances_create:
	entry	a1, 80
	movi	a8, 255
	and	a9, a3, a8
	movi.n	a8, 0
	movi	a10, 146
	bgeu	a10, a9, .LBB14_1
	j	.LBB14_14
.LBB14_1:
	_slli	a9, a9, 5
	add.n	a9, a2, a9
	l32r	a10, .LCPI14_0
	add.n	a10, a9, a10
	l32i.n	a10, a10, 0
	l32r	a11, .LCPI14_1
	add.n	a9, a9, a11
	l32i.n	a9, a9, 0
	and	a9, a9, a10
	bnei	a9, -1, .LBB14_2
	j	.LBB14_27
.LBB14_2:
	l32r	a9, .LCPI14_3
	add.n	a9, a2, a9
	l32i.n	a5, a9, 0
	bnei	a5, 16, .LBB14_3
	j	.LBB14_27
.LBB14_3:
	l32r	a9, .LCPI14_2
	add.n	a9, a2, a9
	l32i.n	a13, a9, 0
	bnei	a13, -1, .LBB14_4
	j	.LBB14_15
.LBB14_4:
	l32i	a15, a1, 84
	l32i	a14, a1, 80
	l32r	a8, .LCPI14_4
	add.n	a9, a2, a8
	movi.n	a8, 0
	l32r	a10, .LCPI14_5
	mov.n	a11, a8
.LBB14_5:
	bne	a11, a10, .LBB14_6
	j	.LBB14_27
.LBB14_6:
	add.n	a12, a9, a11
	l8ui	a12, a12, 0
	addi	a11, a11, 32
	bnei	a12, 2, .LBB14_5
	l32r	a9, .LCPI14_6
	add.n	a9, a2, a9
	l32i.n	a9, a9, 0
	bnei	a9, -1, .LBB14_8
	j	.LBB14_27
.LBB14_8:
	s32i.n	a5, a1, 0
	s32i.n	a7, a1, 8
	s32i.n	a6, a1, 12
	s32i.n	a15, a1, 16
	s32i.n	a14, a1, 20
	s32i.n	a13, a1, 4
	s32i.n	a3, a1, 24
	s32i.n	a4, a1, 36
	l32i	a8, a4, 192
	s32i.n	a8, a1, 28
	movi.n	a3, 0
	movi	a5, 216
	movi.n	a6, 1
	movi	a8, 192
	s32i.n	a8, a1, 32
	l32r	a7, .LCPI14_7
	s32i.n	a2, a1, 40
	j	.LBB14_10
.LBB14_9:
	add.n	a3, a3, a5
	l32r	a8, .LCPI14_8
	beq	a3, a8, .LBB14_21
.LBB14_10:
	add.n	a4, a2, a3
	l32i.n	a8, a4, 0
	and	a8, a8, a6
	beqz	a8, .LBB14_9
	addi	a10, a4, 16
	l32i.n	a11, a1, 36
	l32i.n	a12, a1, 32
	callx8	a7
	l32i.n	a2, a1, 40
	bnez	a10, .LBB14_9
	l32i	a8, a4, 208
	l32i.n	a9, a1, 28
	bne	a8, a9, .LBB14_9
	l32i.n	a14, a4, 12
	l32i.n	a15, a4, 8
	movi.n	a8, 0
	movi.n	a9, 1
	mov.n	a10, a8
	j	.LBB14_17
.LBB14_14:
.LBB14_15:
	mov.n	a2, a8
	mov.n	a3, a13
	retw.n
.LBB14_16:
	add.n	a10, a10, a5
	l32r	a11, .LCPI14_8
	beq	a10, a11, .LBB14_27
.LBB14_17:
	add.n	a11, a2, a10
	l32i.n	a12, a11, 0
	and	a12, a12, a9
	beqz	a12, .LBB14_16
	l32i.n	a12, a11, 12
	xor	a12, a12, a14
	l32i.n	a13, a11, 8
	xor	a13, a13, a15
	or	a12, a13, a12
	bnez	a12, .LBB14_16
	s32i.n	a15, a1, 28
	s32i.n	a14, a1, 32
	l32i	a9, a11, 212
	beqi	a9, -1, .LBB14_27
	addi.n	a8, a9, 1
	s32i	a8, a11, 212
	l32r	a8, .LCPI14_3
	add.n	a8, a2, a8
	l32i.n	a10, a8, 0
	l32r	a8, .LCPI14_2
	add.n	a8, a2, a8
	l32i.n	a13, a8, 0
	l32i.n	a12, a1, 24
	l32i.n	a14, a1, 20
	l32i.n	a15, a1, 16
	l32i.n	a7, a1, 12
	l32i.n	a11, a1, 8
	j	.LBB14_29
.LBB14_21:
	addmi	a3, a2, 13824
	l32i.n	a14, a3, 0
	addi.n	a7, a14, 1
	movi.n	a8, 0
	beq	a7, a8, .LBB14_23
	mov.n	a6, a8
.LBB14_23:
	l32r	a9, .LCPI14_9
	add.n	a9, a2, a9
	l32i.n	a12, a9, 0
	add.n	a6, a12, a6
	or	a9, a7, a6
	beqz	a9, .LBB14_27
	mov.n	a9, a8
.LBB14_25:
	add.n	a4, a2, a9
	l32i.n	a10, a4, 4
	l32i.n	a11, a4, 0
	or	a10, a11, a10
	beqz	a10, .LBB14_28
	add.n	a9, a9, a5
	l32r	a10, .LCPI14_8
	bne	a9, a10, .LBB14_25
.LBB14_27:
	mov.n	a2, a8
	mov.n	a3, a13
	retw.n
.LBB14_28:
	s32i.n	a12, a1, 32
	s32i.n	a12, a4, 12
	s32i.n	a14, a1, 28
	s32i.n	a14, a4, 8
	movi.n	a8, 0
	s32i.n	a8, a4, 4
	movi.n	a5, 1
	s32i.n	a5, a4, 0
	addi	a10, a4, 16
	movi	a12, 196
	l32r	a8, .LCPI14_10
	l32i.n	a11, a1, 36
	callx8	a8
	l32i.n	a2, a1, 40
	s32i	a5, a4, 212
	s32i.n	a7, a3, 0
	l32r	a8, .LCPI14_9
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32i.n	a12, a1, 24
	l32i.n	a13, a1, 4
	l32i.n	a14, a1, 20
	l32i.n	a15, a1, 16
	l32i.n	a7, a1, 12
	l32i.n	a11, a1, 8
	l32i.n	a10, a1, 0
.LBB14_29:
	l32r	a8, .LCPI14_2
	add.n	a8, a2, a8
	addi.n	a9, a13, 1
	s32i.n	a9, a8, 0
	bltui	a10, 16, .LBB14_30
	j	.LBB14_31
.LBB14_30:
	movi	a8, 576
	mull	a8, a10, a8
	add.n	a9, a2, a8
	l32r	a8, .LCPI14_13
	add.n	a8, a9, a8
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI14_14
	add.n	a8, a9, a8
	s32i.n	a7, a8, 0
	l32r	a8, .LCPI14_15
	add.n	a8, a9, a8
	movi.n	a10, 0
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_16
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_17
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_18
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_19
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_20
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_21
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_22
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_23
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_24
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_25
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_26
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_27
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_28
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_29
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_30
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_31
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_32
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_33
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_34
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_35
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_36
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_37
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_38
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_39
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_40
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_41
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_42
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_43
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_44
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_45
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_46
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_47
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_48
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_49
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_50
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_51
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_52
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_53
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_54
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_55
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_56
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_57
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_58
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_59
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_60
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_61
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_62
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_63
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_64
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_65
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_66
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_67
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_68
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_69
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_70
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_71
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_72
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_73
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_74
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_75
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_76
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_77
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_78
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_79
	add.n	a8, a9, a8
	l32i.n	a11, a1, 32
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI14_80
	add.n	a8, a9, a8
	l32i.n	a11, a1, 28
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI14_81
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI14_82
	add.n	a11, a9, a8
	movi.n	a8, 1
	s32i.n	a8, a11, 0
	l32r	a11, .LCPI14_83
	add.n	a11, a9, a11
	s8i	a10, a11, 0
	l32r	a11, .LCPI14_84
	add.n	a11, a9, a11
	s8i	a12, a11, 0
	l32r	a11, .LCPI14_85
	add.n	a11, a9, a11
	s8i	a8, a11, 0
	l32r	a11, .LCPI14_86
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI14_87
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI14_88
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI14_89
	add.n	a11, a9, a11
	s32i.n	a13, a11, 0
	l32r	a11, .LCPI14_90
	add.n	a11, a9, a11
	s8i	a15, a11, 0
	l32r	a11, .LCPI14_91
	add.n	a11, a9, a11
	s8i	a14, a11, 0
	l32r	a11, .LCPI14_92
	add.n	a11, a9, a11
	s8i	a10, a11, 0
	l32r	a11, .LCPI14_93
	add.n	a9, a9, a11
	s32i.n	a10, a9, 0
	l32r	a9, .LCPI14_3
	add.n	a9, a2, a9
	l32i.n	a10, a9, 0
	addi.n	a10, a10, 1
	s32i.n	a10, a9, 0
	mov.n	a2, a8
	mov.n	a3, a13
	retw.n
.LBB14_31:
	movi.n	a11, 16
	l32r	a12, .LCPI14_11
	l32r	a8, .LCPI14_12
	callx8	a8
.Lfunc_end14:
	.size	wanted_instances_create, .Lfunc_end14-wanted_instances_create

	.literal_position
	.literal .LCPI15_0, 19980
	.literal .LCPI15_1, 19976
	.literal .LCPI15_2, 58480
	.literal .LCPI15_3, 58472
	.literal .LCPI15_4, memcmp
	.literal .LCPI15_5, 13824
	.literal .LCPI15_6, 13828
	.literal .LCPI15_7, memcpy
	.literal .LCPI15_8, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.27
	.literal .LCPI15_9, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI15_10, 25196
	.literal .LCPI15_11, 25192
	.literal .LCPI15_12, 25180
	.literal .LCPI15_13, 25176
	.literal .LCPI15_14, 25164
	.literal .LCPI15_15, 25160
	.literal .LCPI15_16, 25148
	.literal .LCPI15_17, 25144
	.literal .LCPI15_18, 25132
	.literal .LCPI15_19, 25128
	.literal .LCPI15_20, 25116
	.literal .LCPI15_21, 25112
	.literal .LCPI15_22, 25100
	.literal .LCPI15_23, 25096
	.literal .LCPI15_24, 25084
	.literal .LCPI15_25, 25080
	.literal .LCPI15_26, 25068
	.literal .LCPI15_27, 25064
	.literal .LCPI15_28, 25052
	.literal .LCPI15_29, 25048
	.literal .LCPI15_30, 25036
	.literal .LCPI15_31, 25032
	.literal .LCPI15_32, 25020
	.literal .LCPI15_33, 25016
	.literal .LCPI15_34, 25004
	.literal .LCPI15_35, 25000
	.literal .LCPI15_36, 24988
	.literal .LCPI15_37, 24984
	.literal .LCPI15_38, 24972
	.literal .LCPI15_39, 24968
	.literal .LCPI15_40, 24956
	.literal .LCPI15_41, 24952
	.literal .LCPI15_42, 24940
	.literal .LCPI15_43, 24936
	.literal .LCPI15_44, 24924
	.literal .LCPI15_45, 24920
	.literal .LCPI15_46, 24908
	.literal .LCPI15_47, 24904
	.literal .LCPI15_48, 24892
	.literal .LCPI15_49, 24888
	.literal .LCPI15_50, 24876
	.literal .LCPI15_51, 24872
	.literal .LCPI15_52, 24860
	.literal .LCPI15_53, 24856
	.literal .LCPI15_54, 24844
	.literal .LCPI15_55, 24840
	.literal .LCPI15_56, 24828
	.literal .LCPI15_57, 24824
	.literal .LCPI15_58, 24812
	.literal .LCPI15_59, 24808
	.literal .LCPI15_60, 24796
	.literal .LCPI15_61, 24792
	.literal .LCPI15_62, 24780
	.literal .LCPI15_63, 24776
	.literal .LCPI15_64, 24764
	.literal .LCPI15_65, 24760
	.literal .LCPI15_66, 24748
	.literal .LCPI15_67, 24744
	.literal .LCPI15_68, 24732
	.literal .LCPI15_69, 24728
	.literal .LCPI15_70, 24716
	.literal .LCPI15_71, 24712
	.literal .LCPI15_72, 24700
	.literal .LCPI15_73, 24696
	.literal .LCPI15_74, 24692
	.literal .LCPI15_75, 24688
	.literal .LCPI15_76, 24684
	.literal .LCPI15_77, 24680
	.literal .LCPI15_78, 25250
	.literal .LCPI15_79, 25249
	.literal .LCPI15_80, 25248
	.literal .LCPI15_81, 25244
	.literal .LCPI15_82, 25240
	.literal .LCPI15_83, 25236
	.literal .LCPI15_84, 25232
	.literal .LCPI15_85, 25216
	.literal .LCPI15_86, 25208
	.section	.text.wanted_instances_create,"ax",@progbits
	.section	.text.wanted_instances_end,"ax",@progbits
	.global	wanted_instances_end
	.p2align	2
	.type	wanted_instances_end,@function
wanted_instances_end:
	entry	a1, 64
	s32i.n	a4, a1, 24
	movi	a8, 255
	and	a9, a3, a8
	movi.n	a8, 0
	movi	a10, 146
	bgeu	a10, a9, .LBB15_1
	j	.LBB15_15
.LBB15_1:
	_slli	a9, a9, 5
	add.n	a9, a2, a9
	l32r	a10, .LCPI15_0
	add.n	a10, a9, a10
	l32i.n	a10, a10, 0
	l32r	a11, .LCPI15_1
	add.n	a9, a9, a11
	l32i.n	a9, a9, 0
	and	a9, a9, a10
	bnei	a9, -1, .LBB15_2
	j	.LBB15_23
.LBB15_2:
	l32r	a9, .LCPI15_3
	add.n	a9, a2, a9
	l32i.n	a10, a9, 0
	bnei	a10, 16, .LBB15_3
	j	.LBB15_23
.LBB15_3:
	l32r	a9, .LCPI15_2
	add.n	a9, a2, a9
	l32i.n	a13, a9, 0
	bnei	a13, -1, .LBB15_4
	j	.LBB15_16
.LBB15_4:
	s32i.n	a10, a1, 0
	s32i.n	a13, a1, 4
	s32i.n	a3, a1, 8
	l32i.n	a8, a1, 24
	l32i	a8, a8, 192
	s32i.n	a8, a1, 12
	movi.n	a3, 0
	movi	a7, 216
	movi.n	a6, 1
	movi	a8, 192
	s32i.n	a8, a1, 16
	l32r	a4, .LCPI15_4
	s32i.n	a2, a1, 20
	j	.LBB15_6
.LBB15_5:
	add.n	a3, a3, a7
	l32r	a8, .LCPI15_5
	beq	a3, a8, .LBB15_17
.LBB15_6:
	add.n	a5, a2, a3
	l32i.n	a8, a5, 0
	and	a8, a8, a6
	beqz	a8, .LBB15_5
	addi	a10, a5, 16
	l32i.n	a11, a1, 24
	l32i.n	a12, a1, 16
	callx8	a4
	l32i.n	a2, a1, 20
	bnez	a10, .LBB15_5
	l32i	a8, a5, 208
	l32i.n	a9, a1, 12
	bne	a8, a9, .LBB15_5
	l32i.n	a14, a5, 12
	l32i.n	a15, a5, 8
	movi.n	a8, 0
	movi.n	a9, 1
	mov.n	a10, a8
	j	.LBB15_11
.LBB15_10:
	add.n	a10, a10, a7
	l32r	a11, .LCPI15_5
	beq	a10, a11, .LBB15_23
.LBB15_11:
	add.n	a11, a2, a10
	l32i.n	a12, a11, 0
	and	a12, a12, a9
	beqz	a12, .LBB15_10
	l32i.n	a12, a11, 12
	xor	a12, a12, a14
	l32i.n	a13, a11, 8
	xor	a13, a13, a15
	or	a12, a13, a12
	bnez	a12, .LBB15_10
	s32i.n	a15, a1, 12
	s32i.n	a14, a1, 16
	l32i	a9, a11, 212
	beqi	a9, -1, .LBB15_23
	addi.n	a8, a9, 1
	s32i	a8, a11, 212
	l32r	a8, .LCPI15_3
	add.n	a8, a2, a8
	l32i.n	a10, a8, 0
	l32r	a8, .LCPI15_2
	add.n	a8, a2, a8
	l32i.n	a13, a8, 0
	l32i.n	a12, a1, 8
	j	.LBB15_25
.LBB15_15:
.LBB15_16:
	mov.n	a2, a8
	mov.n	a3, a13
	retw.n
.LBB15_17:
	addmi	a3, a2, 13824
	l32i.n	a14, a3, 0
	addi.n	a5, a14, 1
	movi.n	a8, 0
	beq	a5, a8, .LBB15_19
	mov.n	a6, a8
.LBB15_19:
	l32r	a9, .LCPI15_6
	add.n	a9, a2, a9
	l32i.n	a12, a9, 0
	add.n	a6, a12, a6
	or	a9, a5, a6
	beqz	a9, .LBB15_23
	mov.n	a9, a8
.LBB15_21:
	add.n	a4, a2, a9
	l32i.n	a10, a4, 4
	l32i.n	a11, a4, 0
	or	a10, a11, a10
	beqz	a10, .LBB15_24
	add.n	a9, a9, a7
	l32r	a10, .LCPI15_5
	bne	a9, a10, .LBB15_21
.LBB15_23:
	mov.n	a2, a8
	mov.n	a3, a13
	retw.n
.LBB15_24:
	s32i.n	a12, a1, 16
	s32i.n	a12, a4, 12
	s32i.n	a14, a1, 12
	s32i.n	a14, a4, 8
	movi.n	a8, 0
	s32i.n	a8, a4, 4
	movi.n	a7, 1
	s32i.n	a7, a4, 0
	addi	a10, a4, 16
	movi	a12, 196
	l32r	a8, .LCPI15_7
	l32i.n	a11, a1, 24
	callx8	a8
	l32i.n	a2, a1, 20
	s32i	a7, a4, 212
	s32i.n	a5, a3, 0
	l32r	a8, .LCPI15_6
	add.n	a8, a2, a8
	s32i.n	a6, a8, 0
	l32i.n	a12, a1, 8
	l32i.n	a13, a1, 4
	l32i.n	a10, a1, 0
.LBB15_25:
	l32r	a8, .LCPI15_2
	add.n	a8, a2, a8
	addi.n	a9, a13, 1
	s32i.n	a9, a8, 0
	bltui	a10, 16, .LBB15_26
	j	.LBB15_27
.LBB15_26:
	movi	a8, 576
	mull	a8, a10, a8
	add.n	a9, a2, a8
	l32r	a8, .LCPI15_10
	add.n	a8, a9, a8
	movi.n	a10, 0
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_11
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_12
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_13
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_14
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_15
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_16
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_17
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_18
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_19
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_20
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_21
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_22
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_23
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_24
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_25
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_26
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_27
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_28
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_29
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_30
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_31
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_32
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_33
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_34
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_35
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_36
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_37
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_38
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_39
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_40
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_41
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_42
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_43
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_44
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_45
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_46
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_47
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_48
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_49
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_50
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_51
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_52
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_53
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_54
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_55
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_56
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_57
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_58
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_59
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_60
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_61
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_62
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_63
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_64
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_65
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_66
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_67
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_68
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_69
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_70
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_71
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_72
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_73
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_74
	add.n	a8, a9, a8
	l32i.n	a11, a1, 16
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI15_75
	add.n	a8, a9, a8
	l32i.n	a11, a1, 12
	s32i.n	a11, a8, 0
	l32r	a8, .LCPI15_76
	add.n	a8, a9, a8
	s32i.n	a10, a8, 0
	l32r	a8, .LCPI15_77
	add.n	a11, a9, a8
	movi.n	a8, 1
	s32i.n	a8, a11, 0
	l32r	a11, .LCPI15_78
	add.n	a11, a9, a11
	s8i	a10, a11, 0
	l32r	a11, .LCPI15_79
	add.n	a11, a9, a11
	s8i	a12, a11, 0
	l32r	a11, .LCPI15_80
	add.n	a11, a9, a11
	s8i	a8, a11, 0
	l32r	a11, .LCPI15_81
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI15_82
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI15_83
	add.n	a11, a9, a11
	s32i.n	a10, a11, 0
	l32r	a11, .LCPI15_84
	add.n	a11, a9, a11
	s32i.n	a13, a11, 0
	l32r	a11, .LCPI15_85
	add.n	a11, a9, a11
	s8i	a8, a11, 0
	l32r	a11, .LCPI15_86
	add.n	a9, a9, a11
	s32i.n	a10, a9, 0
	l32r	a9, .LCPI15_3
	add.n	a9, a2, a9
	l32i.n	a10, a9, 0
	addi.n	a10, a10, 1
	s32i.n	a10, a9, 0
	mov.n	a2, a8
	mov.n	a3, a13
	retw.n
.LBB15_27:
	movi.n	a11, 16
	l32r	a12, .LCPI15_8
	l32r	a8, .LCPI15_9
	callx8	a8
.Lfunc_end15:
	.size	wanted_instances_end, .Lfunc_end15-wanted_instances_end

	.literal_position
	.literal .LCPI16_0, 33926
	.literal .LCPI16_1, 58502
	.literal .LCPI16_2, 13828
	.literal .LCPI16_3, 13612
	.literal .LCPI16_4, 13608
	.literal .LCPI16_5, 13396
	.literal .LCPI16_6, 13392
	.literal .LCPI16_7, 13180
	.literal .LCPI16_8, 13176
	.literal .LCPI16_9, 12964
	.literal .LCPI16_10, 12960
	.literal .LCPI16_11, 12748
	.literal .LCPI16_12, 12744
	.literal .LCPI16_13, 12532
	.literal .LCPI16_14, 12528
	.literal .LCPI16_15, 12316
	.literal .LCPI16_16, 12312
	.literal .LCPI16_17, 12100
	.literal .LCPI16_18, 12096
	.literal .LCPI16_19, 11884
	.literal .LCPI16_20, 11880
	.literal .LCPI16_21, 11668
	.literal .LCPI16_22, 11664
	.literal .LCPI16_23, 11452
	.literal .LCPI16_24, 11448
	.literal .LCPI16_25, 11236
	.literal .LCPI16_26, 11232
	.literal .LCPI16_27, 11020
	.literal .LCPI16_28, 11016
	.literal .LCPI16_29, 10804
	.literal .LCPI16_30, 10800
	.literal .LCPI16_31, 10588
	.literal .LCPI16_32, 10584
	.literal .LCPI16_33, 10372
	.literal .LCPI16_34, 10368
	.literal .LCPI16_35, 10156
	.literal .LCPI16_36, 10152
	.literal .LCPI16_37, 9940
	.literal .LCPI16_38, 9936
	.literal .LCPI16_39, 9724
	.literal .LCPI16_40, 9720
	.literal .LCPI16_41, 9508
	.literal .LCPI16_42, 9504
	.literal .LCPI16_43, 9292
	.literal .LCPI16_44, 9288
	.literal .LCPI16_45, 9076
	.literal .LCPI16_46, 9072
	.literal .LCPI16_47, 8860
	.literal .LCPI16_48, 8856
	.literal .LCPI16_49, 8644
	.literal .LCPI16_50, 8640
	.literal .LCPI16_51, 8428
	.literal .LCPI16_52, 8424
	.literal .LCPI16_53, 8212
	.literal .LCPI16_54, 8208
	.literal .LCPI16_55, 7996
	.literal .LCPI16_56, 7992
	.literal .LCPI16_57, 7780
	.literal .LCPI16_58, 7776
	.literal .LCPI16_59, 7564
	.literal .LCPI16_60, 7560
	.literal .LCPI16_61, 7348
	.literal .LCPI16_62, 7344
	.literal .LCPI16_63, 7132
	.literal .LCPI16_64, 7128
	.literal .LCPI16_65, 6916
	.literal .LCPI16_66, 6700
	.literal .LCPI16_67, 6696
	.literal .LCPI16_68, 6484
	.literal .LCPI16_69, 6480
	.literal .LCPI16_70, 6268
	.literal .LCPI16_71, 6264
	.literal .LCPI16_72, 6052
	.literal .LCPI16_73, 6048
	.literal .LCPI16_74, 5836
	.literal .LCPI16_75, 5832
	.literal .LCPI16_76, 5620
	.literal .LCPI16_77, 5616
	.literal .LCPI16_78, 5404
	.literal .LCPI16_79, 5400
	.literal .LCPI16_80, 5188
	.literal .LCPI16_81, 5184
	.literal .LCPI16_82, 4972
	.literal .LCPI16_83, 4968
	.literal .LCPI16_84, 4756
	.literal .LCPI16_85, 4752
	.literal .LCPI16_86, 4540
	.literal .LCPI16_87, 4536
	.literal .LCPI16_88, 4324
	.literal .LCPI16_89, 4320
	.literal .LCPI16_90, 4108
	.literal .LCPI16_91, 4104
	.literal .LCPI16_92, 3892
	.literal .LCPI16_93, 3888
	.literal .LCPI16_94, 3676
	.literal .LCPI16_95, 3672
	.literal .LCPI16_96, 3460
	.literal .LCPI16_97, 3456
	.literal .LCPI16_98, 3244
	.literal .LCPI16_99, 3240
	.literal .LCPI16_100, 3028
	.literal .LCPI16_101, 3024
	.literal .LCPI16_102, 2812
	.literal .LCPI16_103, 2808
	.literal .LCPI16_104, 2596
	.literal .LCPI16_105, 2592
	.literal .LCPI16_106, 2380
	.literal .LCPI16_107, 2376
	.literal .LCPI16_108, 2164
	.literal .LCPI16_109, 2160
	.literal .LCPI16_110, 13832
	.literal .LCPI16_111, 6144
	.literal .LCPI16_112, 19976
	.literal .LCPI16_113, 4704
	.literal .LCPI16_114, 33324
	.literal .LCPI16_115, 33320
	.literal .LCPI16_116, 32748
	.literal .LCPI16_117, 32744
	.literal .LCPI16_118, 32172
	.literal .LCPI16_119, 32168
	.literal .LCPI16_120, 31596
	.literal .LCPI16_121, 31592
	.literal .LCPI16_122, 31020
	.literal .LCPI16_123, 31016
	.literal .LCPI16_124, 30444
	.literal .LCPI16_125, 30440
	.literal .LCPI16_126, 29868
	.literal .LCPI16_127, 29864
	.literal .LCPI16_128, 29292
	.literal .LCPI16_129, 29288
	.literal .LCPI16_130, 28716
	.literal .LCPI16_131, 28712
	.literal .LCPI16_132, 28140
	.literal .LCPI16_133, 28136
	.literal .LCPI16_134, 27564
	.literal .LCPI16_135, 27560
	.literal .LCPI16_136, 26988
	.literal .LCPI16_137, 26984
	.literal .LCPI16_138, 26412
	.literal .LCPI16_139, 26408
	.literal .LCPI16_140, 25836
	.literal .LCPI16_141, 25832
	.literal .LCPI16_142, 25260
	.literal .LCPI16_143, 25256
	.literal .LCPI16_144, 24684
	.literal .LCPI16_145, 24680
	.literal .LCPI16_146, 58480
	.literal .LCPI16_147, 58476
	.literal .LCPI16_148, 58472
	.section	.text.wanted_instances_end,"ax",@progbits
	.section	.text.wanted_instances_init,"ax",@progbits
	.global	wanted_instances_init
	.p2align	2
	.type	wanted_instances_init,@function
wanted_instances_init:
	entry	a1, 32
	l32r	a8, .LCPI16_0
	movi.n	a9, 2
.LBB16_1:
	add.n	a10, a2, a8
	s8i	a9, a10, 0
	addi	a8, a8, 32
	l32r	a10, .LCPI16_1
	bne	a8, a10, .LBB16_1
	movi.n	a9, 0
	s32i	a9, a2, 868
	s32i	a9, a2, 864
	s32i	a9, a2, 652
	s32i	a9, a2, 648
	s32i	a9, a2, 436
	s32i	a9, a2, 432
	s32i	a9, a2, 220
	s32i	a9, a2, 216
	s32i.n	a9, a2, 4
	s32i.n	a9, a2, 0
	l32r	a8, .LCPI16_2
	add.n	a8, a2, a8
	s32i.n	a9, a8, 0
	addmi	a10, a2, 13824
	movi.n	a8, 1
	s32i.n	a8, a10, 0
	l32r	a10, .LCPI16_3
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_4
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_5
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_6
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_7
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_8
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_9
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_10
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_11
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_12
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_13
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_14
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_15
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_16
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_17
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_18
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_19
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_20
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_21
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_22
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_23
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_24
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_25
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_26
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_27
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_28
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_29
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_30
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_31
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_32
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_33
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_34
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_35
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_36
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_37
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_38
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_39
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_40
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_41
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_42
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_43
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_44
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_45
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_46
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_47
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_48
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_49
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_50
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_51
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_52
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_53
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_54
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_55
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_56
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_57
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_58
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_59
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_60
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_61
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_62
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_63
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_64
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_65
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	addmi	a10, a2, 6912
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_66
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_67
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_68
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_69
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_70
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_71
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_72
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_73
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_74
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_75
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_76
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_77
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_78
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_79
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_80
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_81
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_82
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_83
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_84
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_85
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_86
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_87
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_88
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_89
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_90
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_91
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_92
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_93
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_94
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_95
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_96
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_97
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_98
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_99
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_100
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_101
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_102
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_103
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_104
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_105
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_106
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_107
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_108
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_109
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	movi	a10, 1948
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	movi	a10, 1944
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	movi	a10, 1732
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	movi	a10, 1728
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	movi	a10, 1516
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	movi	a10, 1512
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	movi	a10, 1300
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	movi	a10, 1296
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	movi	a10, 1084
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	movi	a10, 1080
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_110
	add.n	a10, a2, a10
	mov.n	a11, a9
.LBB16_3:
	add.n	a12, a10, a11
	s32i.n	a9, a12, 4
	s32i.n	a9, a12, 0
	addi	a11, a11, 48
	l32r	a12, .LCPI16_111
	bne	a11, a12, .LBB16_3
	l32r	a9, .LCPI16_112
	add.n	a10, a2, a9
	movi.n	a11, 0
	movi.n	a9, -1
.LBB16_5:
	add.n	a12, a10, a11
	s32i.n	a9, a12, 4
	s32i.n	a9, a12, 0
	addi	a11, a11, 32
	l32r	a12, .LCPI16_113
	bne	a11, a12, .LBB16_5
	l32r	a10, .LCPI16_114
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_115
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_116
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_117
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_118
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_119
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_120
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_121
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_122
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_123
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_124
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_125
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_126
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_127
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_128
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_129
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_130
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_131
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_132
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_133
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_134
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_135
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_136
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_137
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_138
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_139
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_140
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_141
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_142
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_143
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_144
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a10, .LCPI16_145
	add.n	a10, a2, a10
	s32i.n	a9, a10, 0
	l32r	a9, .LCPI16_146
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI16_147
	add.n	a9, a2, a9
	s32i.n	a8, a9, 0
	l32r	a9, .LCPI16_148
	add.n	a9, a2, a9
	movi.n	a10, 0
	s32i.n	a10, a9, 0
	mov.n	a2, a8
	retw.n
.Lfunc_end16:
	.size	wanted_instances_init, .Lfunc_end16-wanted_instances_init

	.literal_position
	.literal .LCPI17_0, 19980
	.literal .LCPI17_1, 19976
	.literal .LCPI17_2, 20000
	.literal .LCPI17_3, 13832
	.literal .LCPI17_4, 33896
	.literal .LCPI17_5, 33912
	.literal .LCPI17_6, 33926
	.literal .LCPI17_7, 24576
	.literal .LCPI17_8, 33920
	.literal .LCPI17_9, 65535
	.literal .LCPI17_10, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.38
	.literal .LCPI17_11, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI17_12, __adddf3
	.literal .LCPI17_13, __unorddf2
	.literal .LCPI17_14, 2146959360
	.literal .LCPI17_15, __nedf2
	.literal .LCPI17_16, __eqdf2
	.literal .LCPI17_17, __gedf2
	.literal .LCPI17_18, __unorddf2
	.literal .LCPI17_19, 58440
	.literal .LCPI17_20, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.37
	.literal .LCPI17_21, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI17_22, 58472
	.literal .LCPI17_23, __unorddf2
	.literal .LCPI17_24, __nedf2
	.literal .LCPI17_25, __eqdf2
	.literal .LCPI17_26, __gedf2
	.literal .LCPI17_27, __unorddf2
	.section	.text.wanted_instances_init,"ax",@progbits
	.section	.text.wanted_instances_max,"ax",@progbits
	.global	wanted_instances_max
	.p2align	2
	.type	wanted_instances_max,@function
wanted_instances_max:
	entry	a1, 80
	movi	a8, 255
	and	a4, a4, a8
	movi.n	a5, 0
	movi	a9, 146
	mov.n	a8, a5
	bgeu	a9, a4, .LBB17_1
	j	.LBB17_50
.LBB17_1:
	_slli	a8, a4, 5
	add.n	a9, a3, a8
	l32r	a8, .LCPI17_0
	add.n	a8, a9, a8
	l32i.n	a10, a8, 0
	l32r	a8, .LCPI17_1
	add.n	a8, a9, a8
	l32i.n	a14, a8, 0
	and	a10, a14, a10
	bnei	a10, -1, .LBB17_2
	j	.LBB17_49
.LBB17_2:
	l32r	a10, .LCPI17_2
	add.n	a9, a9, a10
	l32i.n	a6, a9, 0
	l32r	a9, .LCPI17_3
	add.n	a15, a3, a9
	l32i.n	a9, a8, 12
	s32i.n	a9, a1, 36
	l32i.n	a8, a8, 8
	s32i.n	a8, a1, 40
	movi.n	a10, 0
	l32r	a9, .LCPI17_4
	mov.n	a7, a10
.LBB17_3:
	mov.n	a11, a7
	mov.n	a5, a9
	j	.LBB17_5
.LBB17_4:
	addi	a5, a5, 32
	l32r	a8, .LCPI17_22
	bne	a5, a8, .LBB17_5
	j	.LBB17_37
.LBB17_5:
	add.n	a8, a3, a5
	l8ui	a9, a8, 30
	beqi	a9, 2, .LBB17_4
	l8ui	a9, a8, 28
	bne	a9, a4, .LBB17_4
	l32i.n	a9, a8, 20
	bne	a9, a6, .LBB17_4
	s32i.n	a10, a1, 28
	l32i.n	a8, a8, 16
	addi	a12, a5, 32
	movi.n	a9, 0
	j	.LBB17_10
.LBB17_9:
	addi	a9, a9, 32
	l32r	a10, .LCPI17_7
	bne	a9, a10, .LBB17_10
	j	.LBB17_54
.LBB17_10:
	add.n	a10, a3, a9
	l32r	a13, .LCPI17_6
	add.n	a13, a10, a13
	l8ui	a13, a13, 0
	beqi	a13, 2, .LBB17_9
	l32r	a13, .LCPI17_5
	add.n	a13, a10, a13
	l32i.n	a13, a13, 0
	bne	a13, a8, .LBB17_9
	l32r	a8, .LCPI17_6
	add.n	a8, a10, a8
	l8ui	a8, a8, 0
	bnei	a8, 2, .LBB17_13
	j	.LBB17_57
.LBB17_13:
	l32r	a8, .LCPI17_8
	add.n	a8, a10, a8
	l16ui	a10, a8, 0
	movi.n	a7, 0
	l32r	a8, .LCPI17_9
	s32i.n	a14, a1, 12
	s32i.n	a15, a1, 8
	s32i.n	a7, a1, 32
	s32i.n	a12, a1, 4
	s32i.n	a11, a1, 24
	beq	a10, a8, .LBB17_18
	movi	a8, 127
	bgeu	a8, a10, .LBB17_15
	j	.LBB17_59
.LBB17_15:
	movi.n	a8, 48
	mull	a8, a10, a8
	add.n	a8, a15, a8
	l32i.n	a10, a8, 0
	movi.n	a9, 1
	and	a10, a10, a9
	beqz	a10, .LBB17_54
	l8ui	a10, a8, 44
	and	a9, a10, a9
	movi.n	a13, 0
	bne	a9, a13, .LBB17_19
	mov.n	a12, a13
	j	.LBB17_20
.LBB17_18:
	mov.n	a9, a7
	mov.n	a13, a7
	j	.LBB17_23
.LBB17_19:
	l32i.n	a12, a8, 8
.LBB17_20:
	beq	a9, a13, .LBB17_22
	l32i.n	a13, a8, 12
.LBB17_22:
	l32i.n	a10, a8, 32
	l32i.n	a11, a8, 36
	l32r	a8, .LCPI17_12
	callx8	a8
	mov.n	a9, a10
	mov.n	a13, a11
	l32i.n	a11, a1, 24
.LBB17_23:
	l32r	a8, .LCPI17_13
	l32i.n	a7, a1, 28
	mov.n	a10, a7
	s32i.n	a9, a1, 16
	mov.n	a12, a9
	s32i.n	a13, a1, 20
	callx8	a8
	mov.n	a9, a7
	bnez	a10, .LBB17_36
	movi.n	a7, 0
	l32r	a8, .LCPI17_15
	mov.n	a10, a9
	l32i.n	a11, a1, 24
	mov.n	a12, a7
	mov.n	a13, a7
	callx8	a8
	bnez	a10, .LBB17_26
	movi.n	a12, 0
	l32r	a8, .LCPI17_16
	l32i.n	a10, a1, 16
	l32i.n	a11, a1, 20
	mov.n	a13, a12
	callx8	a8
	mov.n	a9, a7
	beqz	a10, .LBB17_33
.LBB17_26:
	l32r	a8, .LCPI17_17
	l32i.n	a10, a1, 16
	l32i.n	a11, a1, 20
	l32i.n	a12, a1, 28
	l32i.n	a7, a1, 24
	mov.n	a13, a7
	callx8	a8
	mov.n	a11, a7
	movi.n	a7, -1
	mov.n	a8, a11
	s32i.n	a10, a1, 32
	bge	a7, a10, .LBB17_28
	l32i.n	a8, a1, 20
.LBB17_28:
	s32i.n	a8, a1, 0
	l32r	a8, .LCPI17_18
	l32i.n	a10, a1, 28
	mov.n	a12, a10
	mov.n	a13, a11
	callx8	a8
	movi.n	a8, 0
	l32i.n	a11, a1, 20
	beq	a10, a8, .LBB17_34
	l32i.n	a9, a1, 16
	l32i.n	a12, a1, 32
	blt	a7, a12, .LBB17_35
.LBB17_30:
	bne	a10, a8, .LBB17_32
.LBB17_31:
	l32i.n	a9, a1, 28
.LBB17_32:
	mov.n	a7, a11
.LBB17_33:
	l32r	a8, .LCPI17_19
	l32i.n	a14, a1, 12
	l32i.n	a15, a1, 8
	mov.n	a10, a9
	l32i.n	a9, a1, 4
	beq	a5, a8, .LBB17_38
	j	.LBB17_3
.LBB17_34:
	l32i.n	a11, a1, 0
	l32i.n	a9, a1, 16
	l32i.n	a12, a1, 32
	bge	a7, a12, .LBB17_30
.LBB17_35:
	s32i.n	a9, a1, 28
	beq	a10, a8, .LBB17_31
	j	.LBB17_32
.LBB17_36:
	l32r	a7, .LCPI17_14
	l32i.n	a9, a1, 32
	j	.LBB17_33
.LBB17_37:
	mov.n	a7, a11
.LBB17_38:
	movi.n	a5, 1
	and	a8, a14, a5
	beqz	a8, .LBB17_51
	l32r	a8, .LCPI17_23
	s32i.n	a10, a1, 32
	mov.n	a11, a7
	l32i.n	a4, a1, 40
	mov.n	a12, a4
	l32i.n	a3, a1, 36
	mov.n	a13, a3
	callx8	a8
	bnez	a10, .LBB17_58
	movi.n	a6, 0
	l32r	a8, .LCPI17_24
	mov.n	a10, a4
	mov.n	a11, a3
	mov.n	a12, a6
	mov.n	a13, a6
	callx8	a8
	bnez	a10, .LBB17_42
	movi.n	a12, 0
	l32r	a8, .LCPI17_25
	l32i.n	a10, a1, 32
	mov.n	a11, a7
	mov.n	a13, a12
	callx8	a8
	mov.n	a8, a6
	beqz	a10, .LBB17_53
.LBB17_42:
	l32r	a8, .LCPI17_26
	l32i.n	a10, a1, 32
	mov.n	a11, a7
	mov.n	a12, a4
	mov.n	a13, a3
	callx8	a8
	mov.n	a6, a10
	movi.n	a4, -1
	bge	a4, a6, .LBB17_44
	mov.n	a3, a7
.LBB17_44:
	l32r	a8, .LCPI17_27
	l32i.n	a10, a1, 40
	l32i.n	a11, a1, 36
	mov.n	a12, a10
	mov.n	a13, a11
	callx8	a8
	movi.n	a8, 0
	beq	a10, a8, .LBB17_55
	l32i.n	a9, a1, 32
	blt	a4, a6, .LBB17_56
.LBB17_46:
	bne	a10, a8, .LBB17_48
.LBB17_47:
	l32i.n	a9, a1, 40
.LBB17_48:
	mov.n	a6, a9
	j	.LBB17_52
.LBB17_49:
	mov.n	a8, a5
.LBB17_50:
	s32i.n	a5, a2, 0
	s32i.n	a8, a2, 4
	retw.n
.LBB17_51:
	mov.n	a6, a10
.LBB17_52:
	mov.n	a8, a7
.LBB17_53:
	s32i.n	a6, a2, 8
	s32i.n	a8, a2, 12
	movi.n	a8, 0
	s32i.n	a5, a2, 0
	s32i.n	a8, a2, 4
	retw.n
.LBB17_54:
	movi.n	a5, 0
	mov.n	a8, a5
	s32i.n	a5, a2, 0
	s32i.n	a8, a2, 4
	retw.n
.LBB17_55:
	mov.n	a7, a3
	l32i.n	a9, a1, 32
	bge	a4, a6, .LBB17_46
.LBB17_56:
	s32i.n	a9, a1, 40
	beq	a10, a8, .LBB17_47
	j	.LBB17_48
.LBB17_57:
	l32r	a10, .LCPI17_20
	l32r	a8, .LCPI17_21
	callx8	a8
.LBB17_58:
	l32r	a8, .LCPI17_14
	movi.n	a6, 0
	j	.LBB17_53
.LBB17_59:
	movi	a11, 128
	l32r	a12, .LCPI17_10
	l32r	a8, .LCPI17_11
	callx8	a8
.Lfunc_end17:
	.size	wanted_instances_max, .Lfunc_end17-wanted_instances_max

	.literal_position
	.literal .LCPI18_0, 2147483647
	.literal .LCPI18_1, 1048575
	.literal .LCPI18_2, 2146435072
	.literal .LCPI18_3, -1048576
	.literal .LCPI18_4, 2145386496
	.literal .LCPI18_5, 33912
	.literal .LCPI18_6, 33926
	.literal .LCPI18_7, 24576
	.literal .LCPI18_8, 33920
	.literal .LCPI18_9, 65535
	.literal .LCPI18_10, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.29
	.literal .LCPI18_11, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI18_12, __nedf2
	.literal .LCPI18_13, 13832
	.literal .LCPI18_14, 6144
	.literal .LCPI18_15, 13872
	.literal .LCPI18_16, 13868
	.literal .LCPI18_17, 13864
	.literal .LCPI18_18, 13860
	.literal .LCPI18_19, 13856
	.literal .LCPI18_20, 13852
	.literal .LCPI18_21, 13848
	.literal .LCPI18_22, 13844
	.literal .LCPI18_23, 13840
	.literal .LCPI18_24, 13836
	.literal .LCPI18_25, 13876
	.literal .LCPI18_26, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.30
	.literal .LCPI18_27, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI18_28, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.28
	.literal .LCPI18_29, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.section	.text.wanted_instances_max,"ax",@progbits
	.section	.text.wanted_instances_metrics,"ax",@progbits
	.global	wanted_instances_metrics
	.p2align	2
	.type	wanted_instances_metrics,@function
wanted_instances_metrics:
	entry	a1, 48
	mov.n	a5, a2
	l32i.n	a7, a4, 48
	movi.n	a8, 1
	movi.n	a2, 0
	mov.n	a10, a8
	beq	a7, a2, .LBB18_2
	mov.n	a10, a2
.LBB18_2:
	l32i.n	a6, a4, 52
	l32r	a9, .LCPI18_0
	and	a9, a6, a9
	sub	a11, a9, a10
	l32r	a13, .LCPI18_1
	mov.n	a14, a8
	bltu	a11, a13, .LBB18_3
	j	.LBB18_37
.LBB18_3:
	mov.n	a10, a8
	bne	a7, a2, .LBB18_4
	j	.LBB18_38
.LBB18_4:
	mov.n	a12, a10
	beq	a11, a13, .LBB18_5
	j	.LBB18_39
.LBB18_5:
	mov.n	a11, a8
	blt	a6, a2, .LBB18_7
.LBB18_6:
	mov.n	a11, a2
.LBB18_7:
	l32r	a13, .LCPI18_2
	xor	a14, a9, a13
	or	a15, a7, a14
	mov.n	a14, a8
	beq	a15, a2, .LBB18_8
	j	.LBB18_40
.LBB18_8:
	and	a15, a12, a11
	mov.n	a12, a8
	blt	a13, a9, .LBB18_9
	j	.LBB18_41
.LBB18_9:
	or	a14, a15, a14
	beq	a9, a13, .LBB18_11
.LBB18_10:
	mov.n	a10, a12
.LBB18_11:
	or	a10, a14, a10
	l32r	a12, .LCPI18_3
	add.n	a9, a9, a12
	l32r	a12, .LCPI18_4
	bltu	a9, a12, .LBB18_13
	mov.n	a8, a2
.LBB18_13:
	and	a8, a8, a11
	or	a8, a10, a8
	bnez	a8, .LBB18_36
	s32i.n	a6, a1, 8
	l32r	a8, .LCPI18_5
	l32r	a9, .LCPI18_6
	mov.n	a10, a2
	j	.LBB18_16
.LBB18_15:
	addi	a10, a10, 32
	l32r	a11, .LCPI18_7
	bne	a10, a11, .LBB18_16
	j	.LBB18_36
.LBB18_16:
	add.n	a6, a5, a10
	add.n	a11, a6, a9
	l8ui	a11, a11, 0
	beqi	a11, 2, .LBB18_15
	add.n	a11, a6, a8
	l32i.n	a11, a11, 0
	bne	a11, a3, .LBB18_15
	l32r	a8, .LCPI18_6
	add.n	a8, a6, a8
	l8ui	a8, a8, 0
	bnei	a8, 2, .LBB18_19
	j	.LBB18_49
.LBB18_19:
	l32r	a8, .LCPI18_8
	add.n	a8, a6, a8
	l16ui	a10, a8, 0
	l32r	a8, .LCPI18_9
	bne	a10, a8, .LBB18_20
	j	.LBB18_42
.LBB18_20:
	movi	a8, 127
	bgeu	a8, a10, .LBB18_21
	j	.LBB18_51
.LBB18_21:
	l32i.n	a8, a4, 16
	s32i.n	a8, a1, 0
	l32i.n	a8, a4, 0
	s32i.n	a8, a1, 4
.LBB18_22:
	movi.n	a8, 48
	mull	a8, a10, a8
	add.n	a8, a5, a8
	l32r	a9, .LCPI18_15
	add.n	a12, a8, a9
	l32i.n	a11, a4, 8
	l32i.n	a14, a4, 24
	l32i.n	a5, a4, 40
	l32i.n	a9, a4, 32
	s32i.n	a3, a12, 0
	l32r	a12, .LCPI18_16
	add.n	a12, a8, a12
	l32i.n	a13, a4, 12
	l32i.n	a15, a4, 28
	l32i.n	a4, a4, 44
	l32i.n	a3, a1, 8
	s32i.n	a3, a12, 0
	l32r	a12, .LCPI18_17
	add.n	a12, a8, a12
	s32i.n	a7, a12, 0
	movi.n	a2, 1
	and	a7, a9, a2
	movi.n	a12, 0
	bne	a7, a12, .LBB18_24
	mov.n	a4, a12
.LBB18_24:
	l32r	a3, .LCPI18_18
	add.n	a3, a8, a3
	s32i.n	a4, a3, 0
	bne	a7, a12, .LBB18_26
	mov.n	a5, a12
.LBB18_26:
	l32r	a7, .LCPI18_19
	add.n	a7, a8, a7
	s32i.n	a5, a7, 0
	l32i.n	a4, a1, 0
	and	a7, a4, a2
	bne	a7, a12, .LBB18_28
	mov.n	a15, a12
.LBB18_28:
	l32r	a5, .LCPI18_20
	add.n	a5, a8, a5
	s32i.n	a15, a5, 0
	bne	a7, a12, .LBB18_30
	mov.n	a14, a12
.LBB18_30:
	l32r	a15, .LCPI18_21
	add.n	a15, a8, a15
	s32i.n	a14, a15, 0
	l32i.n	a7, a1, 4
	and	a14, a7, a2
	bne	a14, a12, .LBB18_32
	mov.n	a13, a12
.LBB18_32:
	l32r	a15, .LCPI18_22
	add.n	a15, a8, a15
	s32i.n	a13, a15, 0
	bne	a14, a12, .LBB18_34
	mov.n	a11, a12
.LBB18_34:
	l32r	a13, .LCPI18_23
	add.n	a13, a8, a13
	s32i.n	a11, a13, 0
	l32r	a11, .LCPI18_24
	add.n	a11, a8, a11
	s32i.n	a12, a11, 0
	l32r	a11, .LCPI18_13
	add.n	a11, a8, a11
	s32i.n	a2, a11, 0
	l32r	a11, .LCPI18_25
	add.n	a8, a8, a11
	_slli	a11, a4, 1
	or	a11, a11, a7
	_slli	a9, a9, 2
	or	a9, a11, a9
	s8i	a9, a8, 0
	l32r	a8, .LCPI18_6
	add.n	a8, a6, a8
	l8ui	a8, a8, 0
	bnei	a8, 2, .LBB18_35
	j	.LBB18_50
.LBB18_35:
	l32r	a8, .LCPI18_8
	add.n	a8, a6, a8
	s16i	a10, a8, 0
.LBB18_36:
	retw.n
.LBB18_37:
	mov.n	a14, a2
	mov.n	a10, a8
	beq	a7, a2, .LBB18_38
	j	.LBB18_4
.LBB18_38:
	mov.n	a10, a2
	mov.n	a12, a10
	bne	a11, a13, .LBB18_39
	j	.LBB18_5
.LBB18_39:
	mov.n	a12, a14
	mov.n	a11, a8
	blt	a6, a2, .LBB18_52
	j	.LBB18_6
.LBB18_52:
	j	.LBB18_7
.LBB18_40:
	mov.n	a14, a2
	and	a15, a12, a11
	mov.n	a12, a8
	bge	a13, a9, .LBB18_41
	j	.LBB18_9
.LBB18_41:
	mov.n	a12, a2
	or	a14, a15, a14
	beq	a9, a13, .LBB18_53
	j	.LBB18_10
.LBB18_53:
	j	.LBB18_11
.LBB18_42:
	l32i.n	a8, a4, 4
	l32i.n	a9, a4, 20
	or	a8, a8, a9
	l32i.n	a9, a4, 0
	l32i.n	a10, a4, 16
	s32i.n	a9, a1, 4
	s32i.n	a10, a1, 0
	or	a9, a9, a10
	or	a8, a9, a8
	bnez	a8, .LBB18_46
	movi.n	a12, 0
	l32r	a8, .LCPI18_12
	mov.n	a10, a7
	l32i.n	a11, a1, 8
	mov.n	a13, a12
	callx8	a8
	bnez	a10, .LBB18_46
	l32i.n	a8, a4, 36
	l32i.n	a9, a4, 32
	or	a8, a9, a8
	bnez	a8, .LBB18_46
	movi.n	a2, 1
	retw.n
.LBB18_46:
	l32r	a8, .LCPI18_13
	add.n	a8, a5, a8
	movi.n	a2, 0
	mov.n	a9, a2
	mov.n	a10, a2
.LBB18_47:
	add.n	a11, a8, a9
	l32i.n	a12, a11, 4
	l32i.n	a11, a11, 0
	or	a11, a11, a12
	beqz	a11, .LBB18_22
	addi	a9, a9, 48
	addi.n	a10, a10, 1
	l32r	a11, .LCPI18_14
	bne	a9, a11, .LBB18_47
	j	.LBB18_36
.LBB18_49:
	l32r	a10, .LCPI18_28
	l32r	a8, .LCPI18_29
	callx8	a8
.LBB18_50:
	l32r	a10, .LCPI18_26
	l32r	a8, .LCPI18_27
	callx8	a8
.LBB18_51:
	movi	a11, 128
	l32r	a12, .LCPI18_10
	l32r	a8, .LCPI18_11
	callx8	a8
.Lfunc_end18:
	.size	wanted_instances_metrics, .Lfunc_end18-wanted_instances_metrics

	.literal_position
	.literal .LCPI19_0, 58472
	.literal .LCPI19_1, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.1
	.literal .LCPI19_2, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI19_3, 24680
	.literal .LCPI19_4, 33928
	.literal .LCPI19_5, 19976
	.literal .LCPI19_6, memcpy
	.literal .LCPI19_7, .LJTI19_0
	.literal .LCPI19_8, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.19
	.literal .LCPI19_9, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI19_10, 33912
	.literal .LCPI19_11, 33926
	.literal .LCPI19_12, 24576
	.literal .LCPI19_13, 33925
	.literal .LCPI19_14, memcpy
	.literal .LCPI19_15, _RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12signal_childCsegRPBNWAOX8_27wanted_instance_owner_check
	.literal .LCPI19_16, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.20
	.literal .LCPI19_17, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI19_18, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.14
	.literal .LCPI19_19, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI19_20, memcpy
	.literal .LCPI19_21, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.18
	.literal .LCPI19_22, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI19_23, memcpy
	.literal .LCPI19_24, _RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12finish_entryCsegRPBNWAOX8_27wanted_instance_owner_check
	.literal .LCPI19_25, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.17
	.literal .LCPI19_26, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI19_27, memcpy
	.literal .LCPI19_28, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.16
	.literal .LCPI19_29, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI19_30, memcpy
	.literal .LCPI19_31, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.15
	.literal .LCPI19_32, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI19_33, memcpy
	.literal .LCPI19_34, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.10
	.literal .LCPI19_35, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI19_36, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.11
	.literal .LCPI19_37, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI19_38, memcpy
	.literal .LCPI19_39, 33924
	.literal .LCPI19_40, 33916
	.literal .LCPI19_41, 33900
	.literal .LCPI19_42, 33896
	.literal .LCPI19_43, _RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12signal_childCsegRPBNWAOX8_27wanted_instance_owner_check
	.literal .LCPI19_44, 24544
	.literal .LCPI19_45, 13824
	.literal .LCPI19_46, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.9
	.literal .LCPI19_47, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI19_48, memcpy
	.literal .LCPI19_49, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.12
	.literal .LCPI19_50, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI19_51, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.13
	.literal .LCPI19_52, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI19_53, memcpy
	.literal .LCPI19_54, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.7
	.literal .LCPI19_55, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI19_56, memcpy
	.literal .LCPI19_57, _RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12finish_entryCsegRPBNWAOX8_27wanted_instance_owner_check
	.literal .LCPI19_58, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.8
	.literal .LCPI19_59, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI19_60, memcpy
	.literal .LCPI19_61, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.5
	.literal .LCPI19_62, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI19_63, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.6
	.literal .LCPI19_64, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI19_65, 58476
	.literal .LCPI19_66, 33927
	.literal .LCPI19_67, 33920
	.literal .LCPI19_68, 65535
	.literal .LCPI19_69, 33908
	.literal .LCPI19_70, 33904
	.literal .LCPI19_71, memcpy
	.literal .LCPI19_72, memcpy
	.literal .LCPI19_73, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.4
	.literal .LCPI19_74, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.literal .LCPI19_75, _RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12signal_childCsegRPBNWAOX8_27wanted_instance_owner_check
	.literal .LCPI19_76, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.21
	.literal .LCPI19_77, _RNvNtNtCsl0oeNk2RCTH_4core5slice5index16slice_index_fail
	.literal .LCPI19_78, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.2
	.literal .LCPI19_79, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI19_80, _RNvMs1_NtCsjJ35ykBksse_12wanted_round7win_keyINtB5_4KeysKj40_Kjc0_E7releaseCsegRPBNWAOX8_27wanted_instance_owner_check
	.literal .LCPI19_81, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.3
	.literal .LCPI19_82, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.section	.text.wanted_instances_metrics,"ax",@progbits
	.section	.text.wanted_instances_next,"ax",@progbits
	.global	wanted_instances_next
	.p2align	2
	.type	wanted_instances_next,@function
wanted_instances_next:
	entry	a1, 688
	l32r	a8, .LCPI19_0
	add.n	a8, a3, a8
	l32i.n	a7, a8, 0
	bnez	a7, .LBB19_1
	j	.LBB19_175
.LBB19_1:
	addi.n	a10, a7, -1
	movi.n	a8, 16
	bgeu	a8, a7, .LBB19_2
	j	.LBB19_193
.LBB19_2:
	movi	a15, 576
	mull	a8, a10, a15
	l32r	a9, .LCPI19_3
	add.n	a13, a3, a9
	add.n	a8, a13, a8
	l32i.n	a9, a8, 4
	l32i.n	a11, a8, 0
	and	a9, a11, a9
	bnei	a9, -1, .LBB19_3
	j	.LBB19_175
.LBB19_3:
	l32i	a8, a8, 552
	beq	a8, a4, .LBB19_4
	j	.LBB19_175
.LBB19_4:
	s32i.n	a2, a1, 44
	movi	a8, 255
	s32i.n	a8, a1, 52
	l32r	a8, .LCPI19_4
	add.n	a8, a3, a8
	s32i.n	a8, a1, 8
	l32r	a8, .LCPI19_5
	add.n	a8, a3, a8
	s32i.n	a8, a1, 12
	addi	a8, a1, 56
	addi	a9, a8, 16
	s32i.n	a9, a1, 40
	addi.n	a14, a8, 8
	movi	a12, 568
	l32r	a4, .LCPI19_6
	movi	a2, 536
	l32r	a8, .LCPI19_7
	s32i.n	a8, a1, 48
	s32i.n	a14, a1, 24
	s32i.n	a4, a1, 20
	s32i.n	a15, a1, 32
	s32i.n	a13, a1, 28
	s32i.n	a12, a1, 36
	s32i.n	a2, a1, 16
.LBB19_5:
	mull	a8, a10, a15
	add.n	a5, a13, a8
	l32i.n	a8, a5, 4
	l32i.n	a6, a5, 0
	and	a9, a6, a8
	bnei	a9, -1, .LBB19_6
	j	.LBB19_165
.LBB19_6:
	s32i.n	a6, a1, 56
	s32i.n	a8, a1, 60
	addi.n	a11, a5, 8
	mov.n	a10, a14
	callx8	a4
	addi	a8, a1, 56
	add.n	a8, a8, a2
	l8ui	a8, a8, 0
	l32i.n	a9, a1, 48
	addx4	a8, a8, a9
	l32i.n	a8, a8, 0
	movi.n	a13, 1
	movi	a2, 216
	jx	a8
.LBB19_7:
	movi	a8, 570
	addi	a9, a1, 56
	add.n	a10, a9, a8
	l8ui	a10, a10, 0
	beqz	a10, .LBB19_47
	beqi	a10, 1, .LBB19_200
	j	.LBB19_118
.LBB19_200:
	j	.LBB19_136
.LBB19_9:
	movi	a8, 570
	addi	a9, a1, 56
	add.n	a9, a9, a8
	l8ui	a9, a9, 0
	bnez	a9, .LBB19_118
	l32i	a9, a1, 584
	beqi	a9, 1, .LBB19_11
	j	.LBB19_184
.LBB19_11:
	l32i	a4, a1, 588
	movi.n	a9, 0
	j	.LBB19_13
.LBB19_12:
	addi	a9, a9, 32
	l32r	a10, .LCPI19_12
	bne	a9, a10, .LBB19_13
	j	.LBB19_174
.LBB19_13:
	add.n	a10, a3, a9
	l32r	a11, .LCPI19_11
	add.n	a11, a10, a11
	l8ui	a11, a11, 0
	beqi	a11, 2, .LBB19_12
	l32r	a11, .LCPI19_10
	add.n	a11, a10, a11
	l32i.n	a11, a11, 0
	bne	a11, a4, .LBB19_12
	l32r	a9, .LCPI19_11
	add.n	a9, a10, a9
	l8ui	a9, a9, 0
	bnei	a9, 2, .LBB19_16
	j	.LBB19_187
.LBB19_16:
	l32r	a9, .LCPI19_13
	add.n	a9, a10, a9
	l8ui	a10, a9, 0
	movi	a11, 191
	and	a10, a10, a11
	s8i	a10, a9, 0
	addi	a2, a1, 56
	add.n	a8, a2, a8
	s8i	a13, a8, 0
	movi	a12, 576
	l32r	a8, .LCPI19_14
	mov.n	a10, a5
	mov.n	a11, a2
	mov.n	a7, a13
	callx8	a8
	mov.n	a11, a7
	movi	a8, 569
	add.n	a8, a2, a8
	l8ui	a8, a8, 0
	movi	a9, 147
	bltu	a8, a9, .LBB19_17
	j	.LBB19_174
.LBB19_17:
	_slli	a8, a8, 5
	l32i.n	a9, a1, 12
	add.n	a8, a9, a8
	l32i.n	a9, a8, 4
	l32i.n	a10, a8, 0
	and	a9, a10, a9
	bnei	a9, -1, .LBB19_18
	j	.LBB19_174
.LBB19_18:
	l8ui	a8, a8, 17
	and	a8, a8, a11
	bnez	a8, .LBB19_131
	l32i	a11, a1, 608
	l32r	a8, .LCPI19_15
	mov.n	a10, a3
	mov.n	a12, a4
	j	.LBB19_32
.LBB19_20:
	movi	a8, 570
	addi	a9, a1, 56
	add.n	a9, a9, a8
	l8ui	a9, a9, 0
	beqz	a9, .LBB19_74
	beqi	a9, 1, .LBB19_22
	j	.LBB19_103
.LBB19_22:
	l32i	a10, a1, 620
	l32i	a9, a1, 616
	bltu	a10, a9, .LBB19_23
	j	.LBB19_146
.LBB19_23:
	movi.n	a8, 31
	bgeu	a8, a10, .LBB19_24
	j	.LBB19_197
.LBB19_24:
	_slli	a8, a10, 4
	l32i.n	a9, a1, 40
	add.n	a8, a9, a8
	l32i.n	a9, a8, 0
	movi.n	a11, 1
	and	a9, a9, a11
	bnez	a9, .LBB19_25
	j	.LBB19_186
.LBB19_25:
	l32i.n	a7, a8, 12
	l32i.n	a6, a8, 8
	addi.n	a8, a10, 1
	s32i	a8, a1, 620
	addi	a4, a1, 56
	movi	a12, 576
	l32r	a8, .LCPI19_38
	mov.n	a10, a5
	mov.n	a11, a4
	callx8	a8
	movi	a8, 569
	add.n	a8, a4, a8
	l8ui	a8, a8, 0
	movi.n	a9, 0
	l32i	a10, a1, 612
	j	.LBB19_27
.LBB19_26:
	addi	a9, a9, 32
	l32r	a11, .LCPI19_12
	bne	a9, a11, .LBB19_27
	j	.LBB19_131
.LBB19_27:
	add.n	a11, a3, a9
	l32r	a12, .LCPI19_11
	add.n	a12, a11, a12
	l8ui	a12, a12, 0
	beqi	a12, 2, .LBB19_26
	l32i.n	a12, a1, 52
	and	a12, a8, a12
	l32r	a13, .LCPI19_39
	add.n	a13, a11, a13
	l8ui	a13, a13, 0
	bne	a13, a12, .LBB19_26
	l32r	a12, .LCPI19_40
	add.n	a12, a11, a12
	l32i.n	a12, a12, 0
	bne	a12, a10, .LBB19_26
	l32r	a12, .LCPI19_41
	add.n	a12, a11, a12
	l32i.n	a12, a12, 0
	xor	a12, a12, a7
	l32r	a13, .LCPI19_42
	add.n	a13, a11, a13
	l32i.n	a13, a13, 0
	xor	a13, a13, a6
	or	a12, a13, a12
	bnez	a12, .LBB19_26
	l32r	a8, .LCPI19_10
	add.n	a8, a11, a8
	l32i.n	a12, a8, 0
	l32i	a11, a1, 608
	l32r	a8, .LCPI19_43
	mov.n	a10, a3
.LBB19_32:
	callx8	a8
	l32i.n	a9, a1, 52
	and	a8, a10, a9
	bne	a8, a9, .LBB19_201
	j	.LBB19_131
.LBB19_201:
	j	.LBB19_174
.LBB19_33:
	addi	a8, a1, 56
	l32i	a9, a1, 584
	beqi	a9, 1, .LBB19_34
	j	.LBB19_181
.LBB19_34:
	movi	a9, 537
	add.n	a8, a8, a9
	l8ui	a8, a8, 0
	l32i	a11, a1, 588
	movi.n	a9, 0
	j	.LBB19_36
.LBB19_35:
	addi	a9, a9, 32
	l32r	a10, .LCPI19_12
	bne	a9, a10, .LBB19_36
	j	.LBB19_174
.LBB19_36:
	add.n	a4, a3, a9
	l32r	a10, .LCPI19_11
	add.n	a10, a4, a10
	l8ui	a10, a10, 0
	beqi	a10, 2, .LBB19_35
	l32r	a10, .LCPI19_10
	add.n	a10, a4, a10
	l32i.n	a10, a10, 0
	bne	a10, a11, .LBB19_35
	bnei	a8, 2, .LBB19_39
	j	.LBB19_109
.LBB19_39:
	beqi	a8, 1, .LBB19_40
	j	.LBB19_112
.LBB19_40:
	movi	a8, 570
	addi	a9, a1, 56
	add.n	a9, a9, a8
	l8ui	a9, a9, 0
	beqz	a9, .LBB19_115
	beqi	a9, 1, .LBB19_42
	j	.LBB19_118
.LBB19_42:
	mov.n	a7, a11
	addi	a11, a1, 56
	add.n	a8, a11, a8
	movi.n	a9, 2
	s8i	a9, a8, 0
	movi	a12, 576
	l32r	a8, .LCPI19_23
	mov.n	a10, a5
	callx8	a8
	l32r	a8, .LCPI19_11
	add.n	a8, a4, a8
	l8ui	a8, a8, 0
	bnei	a8, 2, .LBB19_43
	j	.LBB19_191
.LBB19_43:
	l32r	a8, .LCPI19_13
	add.n	a8, a4, a8
	l8ui	a8, a8, 0
	movi.n	a9, 32
	and	a9, a8, a9
	mov.n	a13, a7
	beqz	a9, .LBB19_131
	l32r	a9, .LCPI19_13
	add.n	a9, a4, a9
	movi	a10, 223
	and	a8, a8, a10
	s8i	a8, a9, 0
	l32i	a12, a1, 608
	movi	a8, 632
	add.n	a8, a1, a8
	addi	a10, a8, 0
	l32r	a8, .LCPI19_24
	mov.n	a11, a3
	callx8	a8
	movi	a8, 632
	add.n	a8, a1, a8
	l8ui	a14, a8, 0
	movi	a8, 254
	beq	a14, a8, .LBB19_202
	j	.LBB19_133
.LBB19_202:
	j	.LBB19_174
.LBB19_45:
	movi	a8, 570
	addi	a9, a1, 56
	add.n	a9, a9, a8
	l8ui	a9, a9, 0
	beqz	a9, .LBB19_57
	beqi	a9, 1, .LBB19_203
	j	.LBB19_118
.LBB19_203:
	j	.LBB19_135
.LBB19_47:
	addi	a4, a1, 56
	add.n	a8, a4, a8
	movi.n	a7, 1
	s8i	a7, a8, 0
	movi	a12, 576
	l32r	a8, .LCPI19_72
	mov.n	a10, a5
	mov.n	a11, a4
	callx8	a8
	movi	a8, 569
	add.n	a8, a4, a8
	l8ui	a8, a8, 0
	movi	a9, 147
	bltu	a8, a9, .LBB19_48
	j	.LBB19_174
.LBB19_48:
	_slli	a9, a8, 5
	l32i.n	a10, a1, 12
	add.n	a9, a10, a9
	l32i.n	a10, a9, 4
	l32i.n	a11, a9, 0
	and	a10, a11, a10
	bnei	a10, -1, .LBB19_49
	j	.LBB19_174
.LBB19_49:
	and	a10, a6, a7
	beqz	a10, .LBB19_183
	l32i.n	a9, a9, 24
	l32i	a10, a1, 68
	l32i	a11, a1, 64
	movi.n	a12, 0
	j	.LBB19_52
.LBB19_51:
	addi	a12, a12, 32
	l32r	a13, .LCPI19_12
	bne	a12, a13, .LBB19_52
	j	.LBB19_131
.LBB19_52:
	add.n	a13, a3, a12
	l32r	a14, .LCPI19_11
	add.n	a14, a13, a14
	l8ui	a14, a14, 0
	beqi	a14, 2, .LBB19_51
	l32r	a14, .LCPI19_39
	add.n	a14, a13, a14
	l8ui	a14, a14, 0
	bne	a14, a8, .LBB19_51
	l32r	a14, .LCPI19_40
	add.n	a14, a13, a14
	l32i.n	a14, a14, 0
	bne	a14, a9, .LBB19_51
	l32r	a14, .LCPI19_41
	add.n	a14, a13, a14
	l32i.n	a14, a14, 0
	xor	a14, a14, a10
	l32r	a15, .LCPI19_42
	add.n	a15, a13, a15
	l32i.n	a15, a15, 0
	xor	a15, a15, a11
	or	a14, a15, a14
	bnez	a14, .LBB19_51
	l32r	a8, .LCPI19_10
	add.n	a8, a13, a8
	l32i.n	a12, a8, 0
	l32i	a11, a1, 608
	l32r	a8, .LCPI19_75
	mov.n	a10, a3
	callx8	a8
	movi	a8, 255
	and	a9, a10, a8
	bne	a9, a8, .LBB19_204
	j	.LBB19_131
.LBB19_204:
	j	.LBB19_174
.LBB19_57:
	movi	a9, 569
	addi	a10, a1, 56
	add.n	a9, a10, a9
	l8ui	a9, a9, 0
	movi	a10, 147
	bltu	a9, a10, .LBB19_58
	j	.LBB19_174
.LBB19_58:
	_slli	a10, a9, 5
	l32i.n	a11, a1, 12
	add.n	a11, a11, a10
	l32i.n	a10, a11, 4
	l32i.n	a12, a11, 0
	and	a10, a12, a10
	bnei	a10, -1, .LBB19_59
	j	.LBB19_174
.LBB19_59:
	movi.n	a10, 1
	and	a12, a6, a10
	beqz	a12, .LBB19_182
	l32i.n	a11, a11, 24
	l32i	a12, a1, 68
	l32i	a13, a1, 64
	movi.n	a14, 0
	j	.LBB19_62
.LBB19_61:
	addi	a14, a14, 32
	l32r	a15, .LCPI19_12
	bne	a14, a15, .LBB19_62
	j	.LBB19_73
.LBB19_62:
	add.n	a15, a3, a14
	l32r	a7, .LCPI19_11
	add.n	a7, a15, a7
	l8ui	a7, a7, 0
	beqi	a7, 2, .LBB19_61
	l32r	a7, .LCPI19_39
	add.n	a7, a15, a7
	l8ui	a7, a7, 0
	bne	a7, a9, .LBB19_61
	l32r	a7, .LCPI19_40
	add.n	a7, a15, a7
	l32i.n	a7, a7, 0
	bne	a7, a11, .LBB19_61
	l32r	a7, .LCPI19_41
	add.n	a7, a15, a7
	l32i.n	a7, a7, 0
	xor	a7, a7, a12
	l32r	a6, .LCPI19_42
	add.n	a6, a15, a6
	l32i.n	a6, a6, 0
	xor	a6, a6, a13
	or	a7, a6, a7
	bnez	a7, .LBB19_61
	l32r	a9, .LCPI19_10
	add.n	a9, a15, a9
	l32i.n	a4, a9, 0
	addi	a11, a1, 56
	add.n	a8, a11, a8
	s8i	a10, a8, 0
	s32i	a4, a1, 588
	s32i	a10, a1, 584
	movi	a12, 576
	l32r	a8, .LCPI19_56
	mov.n	a10, a5
	callx8	a8
	movi.n	a9, 0
	j	.LBB19_68
.LBB19_67:
	addi	a9, a9, 32
	l32r	a8, .LCPI19_12
	bne	a9, a8, .LBB19_68
	j	.LBB19_174
.LBB19_68:
	add.n	a8, a3, a9
	l32r	a10, .LCPI19_11
	add.n	a10, a8, a10
	l8ui	a10, a10, 0
	beqi	a10, 2, .LBB19_67
	l32r	a10, .LCPI19_10
	add.n	a10, a8, a10
	l32i.n	a10, a10, 0
	bne	a10, a4, .LBB19_67
	l32r	a9, .LCPI19_11
	add.n	a9, a8, a9
	l8ui	a9, a9, 0
	bnei	a9, 2, .LBB19_71
	j	.LBB19_192
.LBB19_71:
	l32r	a9, .LCPI19_40
	add.n	a9, a8, a9
	movi.n	a10, 0
	s32i.n	a10, a9, 0
	l32r	a9, .LCPI19_13
	add.n	a10, a8, a9
	l8ui	a11, a10, 0
	movi	a7, 254
	and	a9, a11, a7
	s8i	a9, a10, 0
	movi.n	a10, 4
	and	a10, a11, a10
	bnez	a10, .LBB19_132
	l32r	a10, .LCPI19_13
	add.n	a8, a8, a10
	movi.n	a10, 32
	or	a9, a9, a10
	s8i	a9, a8, 0
	j	.LBB19_131
.LBB19_73:
	addi	a11, a1, 56
	add.n	a8, a11, a8
	s8i	a10, a8, 0
	movi.n	a8, 0
	s32i	a8, a1, 584
	movi	a12, 576
	l32r	a8, .LCPI19_60
	j	.LBB19_108
.LBB19_74:
	movi	a9, 569
	addi	a10, a1, 56
	s32i.n	a9, a1, 4
	add.n	a10, a10, a9
	l8ui	a7, a10, 0
	movi	a10, 147
	bltu	a7, a10, .LBB19_75
	j	.LBB19_174
.LBB19_75:
	_slli	a10, a7, 5
	l32i.n	a9, a1, 12
	add.n	a10, a9, a10
	l32i.n	a11, a10, 4
	l32i.n	a12, a10, 0
	and	a11, a12, a11
	bnei	a11, -1, .LBB19_76
	j	.LBB19_174
.LBB19_76:
	l32i.n	a11, a10, 24
	s32i	a11, a1, 612
	movi.n	a12, 0
.LBB19_77:
	l32r	a4, .LCPI19_42
	l32r	a6, .LCPI19_44
	l32i.n	a10, a1, 8
	j	.LBB19_79
.LBB19_78:
	addi	a10, a10, 32
	addi	a6, a6, -32
	l32r	a13, .LCPI19_0
	bne	a4, a13, .LBB19_79
	j	.LBB19_107
.LBB19_79:
	add.n	a13, a3, a4
	l8ui	a14, a13, 30
	addi	a4, a4, 32
	beqi	a14, 2, .LBB19_78
	l32i.n	a9, a1, 52
	and	a14, a7, a9
	l8ui	a15, a13, 28
	bne	a15, a14, .LBB19_78
	l32i.n	a15, a13, 20
	bne	a15, a11, .LBB19_78
	l32i.n	a15, a13, 16
	bgeu	a12, a15, .LBB19_78
	l32r	a7, .LCPI19_0
	bne	a4, a7, .LBB19_85
	mov.n	a12, a15
	j	.LBB19_95
.LBB19_85:
	srli	a7, a6, 5
	j	.LBB19_88
.LBB19_86:
	minu	a15, a15, a6
.LBB19_87:
	addi	a10, a10, 32
	addi.n	a7, a7, -1
	beqz	a7, .LBB19_94
.LBB19_88:
	l8ui	a6, a10, 30
	beqi	a6, 2, .LBB19_87
	l8ui	a6, a10, 28
	bne	a6, a14, .LBB19_87
	l32i.n	a6, a10, 20
	bne	a6, a11, .LBB19_87
	l32i.n	a6, a10, 16
	bgeu	a12, a6, .LBB19_87
	bgeu	a6, a15, .LBB19_86
	mov.n	a13, a10
	j	.LBB19_86
.LBB19_94:
	l32i.n	a12, a13, 16
.LBB19_95:
	l32i	a10, a1, 616
	bnei	a10, 32, .LBB19_96
	j	.LBB19_174
.LBB19_96:
	l32i.n	a14, a13, 4
	l32i.n	a13, a13, 0
	movi.n	a7, 0
	j	.LBB19_98
.LBB19_97:
	add.n	a7, a7, a2
	l32r	a9, .LCPI19_45
	bne	a7, a9, .LBB19_98
	j	.LBB19_174
.LBB19_98:
	add.n	a6, a3, a7
	l32i.n	a4, a6, 0
	movi.n	a15, 1
	and	a4, a4, a15
	beqz	a4, .LBB19_97
	l32i.n	a4, a6, 12
	xor	a4, a4, a14
	l32i.n	a9, a6, 8
	xor	a9, a9, a13
	or	a9, a9, a4
	bnez	a9, .LBB19_97
	l32i	a7, a6, 212
	bnei	a7, -1, .LBB19_101
	j	.LBB19_174
.LBB19_101:
	addi.n	a9, a7, 1
	s32i	a9, a6, 212
	movi.n	a9, 31
	bgeu	a9, a10, .LBB19_102
	j	.LBB19_199
.LBB19_102:
	_slli	a9, a10, 4
	l32i.n	a10, a1, 40
	add.n	a9, a10, a9
	s32i.n	a13, a9, 8
	s32i.n	a15, a9, 0
	s32i.n	a14, a9, 12
	movi.n	a10, 0
	s32i.n	a10, a9, 4
	l32i	a9, a1, 616
	addi.n	a9, a9, 1
	s32i	a9, a1, 616
	addi	a9, a1, 56
	l32i.n	a10, a1, 4
	add.n	a9, a9, a10
	l8ui	a7, a9, 0
	j	.LBB19_77
.LBB19_103:
	movi	a8, 569
	addi	a9, a1, 56
	add.n	a8, a9, a8
	l8ui	a10, a8, 0
	movi	a8, 147
	bltu	a10, a8, .LBB19_104
	j	.LBB19_196
.LBB19_104:
	_slli	a8, a10, 5
	l32i.n	a9, a1, 12
	add.n	a8, a9, a8
	l32i.n	a9, a8, 4
	l32i.n	a10, a8, 0
	and	a9, a10, a9
	bnei	a9, -1, .LBB19_105
	j	.LBB19_185
.LBB19_105:
	l32i.n	a9, a8, 24
	bnei	a9, -1, .LBB19_106
	j	.LBB19_174
.LBB19_106:
	addi.n	a9, a9, 1
	s32i.n	a9, a8, 24
	j	.LBB19_118
.LBB19_107:
	addi	a11, a1, 56
	add.n	a8, a11, a8
	movi.n	a9, 1
	s8i	a9, a8, 0
	movi	a12, 576
	l32r	a8, .LCPI19_48
.LBB19_108:
	mov.n	a10, a5
	callx8	a8
	j	.LBB19_131
.LBB19_109:
	movi	a8, 570
	addi	a9, a1, 56
	add.n	a9, a9, a8
	l8ui	a9, a9, 0
	bnez	a9, .LBB19_118
	mov.n	a6, a11
	addi	a11, a1, 56
	add.n	a8, a11, a8
	movi.n	a9, 1
	s8i	a9, a8, 0
	movi	a12, 576
	l32r	a8, .LCPI19_20
	mov.n	a10, a5
	callx8	a8
	l32r	a8, .LCPI19_11
	add.n	a8, a4, a8
	l8ui	a8, a8, 0
	bnei	a8, 2, .LBB19_111
	j	.LBB19_189
.LBB19_111:
	l32r	a8, .LCPI19_13
	add.n	a8, a4, a8
	l8ui	a8, a8, 0
	movi.n	a9, 8
	and	a10, a8, a9
	bnez	a10, .LBB19_131
	j	.LBB19_177
.LBB19_112:
	movi	a8, 570
	addi	a9, a1, 56
	add.n	a9, a9, a8
	l8ui	a9, a9, 0
	bnez	a9, .LBB19_118
	mov.n	a6, a11
	addi	a11, a1, 56
	add.n	a8, a11, a8
	s8i	a13, a8, 0
	movi	a12, 576
	l32r	a8, .LCPI19_30
	mov.n	a10, a5
	callx8	a8
	l32r	a8, .LCPI19_11
	add.n	a8, a4, a8
	l8ui	a8, a8, 0
	bnei	a8, 2, .LBB19_114
	j	.LBB19_188
.LBB19_114:
	l32r	a8, .LCPI19_13
	add.n	a8, a4, a8
	l8ui	a8, a8, 0
	movi.n	a9, 3
	and	a9, a8, a9
	beqi	a9, 1, .LBB19_205
	j	.LBB19_131
.LBB19_205:
	j	.LBB19_176
.LBB19_115:
	s32i.n	a11, a1, 4
	addi	a11, a1, 56
	add.n	a8, a11, a8
	mov.n	a7, a13
	s8i	a13, a8, 0
	movi	a12, 576
	l32r	a8, .LCPI19_27
	mov.n	a10, a5
	callx8	a8
	l32r	a8, .LCPI19_11
	add.n	a8, a4, a8
	l8ui	a8, a8, 0
	bnei	a8, 2, .LBB19_116
	j	.LBB19_190
.LBB19_116:
	l32r	a8, .LCPI19_13
	add.n	a8, a4, a8
	l8ui	a8, a8, 0
	movi.n	a9, 4
	and	a10, a8, a9
	beqz	a10, .LBB19_179
	l32r	a8, .LCPI19_0
	add.n	a8, a3, a8
	l32i.n	a7, a8, 0
.LBB19_118:
	movi.n	a8, -1
	s32i.n	a8, a5, 0
	l32r	a9, .LCPI19_0
	add.n	a9, a3, a9
	addi.n	a10, a7, -1
	s32i.n	a10, a9, 0
	s32i.n	a8, a5, 4
	l32i	a11, a1, 616
	movi.n	a8, 33
	bltu	a11, a8, .LBB19_119
	j	.LBB19_166
.LBB19_119:
	_slli	a8, a11, 4
	l32i.n	a9, a1, 40
	add.n	a8, a9, a8
.LBB19_120:
	mov.n	a11, a9
	beq	a11, a8, .LBB19_130
	l32i.n	a9, a11, 0
	movi.n	a10, 1
	and	a12, a9, a10
	addi	a9, a11, 16
	beqz	a12, .LBB19_120
	l32i.n	a12, a11, 12
	l32i.n	a13, a11, 8
	movi.n	a14, 0
	j	.LBB19_124
.LBB19_123:
	add.n	a14, a14, a2
	l32r	a11, .LCPI19_45
	bne	a14, a11, .LBB19_124
	j	.LBB19_174
.LBB19_124:
	add.n	a11, a3, a14
	l32i.n	a15, a11, 0
	and	a15, a15, a10
	beqz	a15, .LBB19_123
	l32i.n	a15, a11, 12
	l32i.n	a7, a11, 8
	xor	a7, a7, a13
	xor	a15, a15, a12
	or	a15, a7, a15
	bnez	a15, .LBB19_123
	l32i.n	a12, a11, 0
	and	a10, a12, a10
	beqz	a10, .LBB19_174
	l32i	a10, a11, 212
	bnei	a10, 1, .LBB19_129
	movi.n	a10, 0
	s32i.n	a10, a11, 4
	s32i.n	a10, a11, 0
	j	.LBB19_120
.LBB19_129:
	addi.n	a10, a10, -1
	s32i	a10, a11, 212
	j	.LBB19_120
.LBB19_130:
	addi	a8, a1, 56
	l32i.n	a9, a1, 36
	add.n	a8, a8, a9
	l8ui	a8, a8, 0
	bnei	a8, 1, .LBB19_131
	j	.LBB19_158
.LBB19_131:
	l32r	a8, .LCPI19_0
	add.n	a8, a3, a8
	l32i.n	a7, a8, 0
	addi.n	a10, a7, -1
	l32i.n	a15, a1, 32
	l32i.n	a13, a1, 28
	l32i.n	a14, a1, 24
	l32i.n	a12, a1, 36
	l32i.n	a4, a1, 20
	l32i.n	a2, a1, 16
	bgeui	a10, 16, .LBB19_206
	j	.LBB19_5
.LBB19_206:
	j	.LBB19_195
.LBB19_132:
	l32i	a12, a1, 608
	movi	a8, 632
	add.n	a8, a1, a8
	addi	a10, a8, 0
	l32r	a8, .LCPI19_57
	mov.n	a11, a3
	mov.n	a13, a4
	callx8	a8
	movi	a8, 632
	add.n	a8, a1, a8
	l8ui	a14, a8, 0
	bne	a14, a7, .LBB19_133
	j	.LBB19_174
.LBB19_133:
	l32i.n	a8, a1, 52
	beq	a14, a8, .LBB19_131
	l32i	a9, a1, 644
	l32i	a10, a1, 640
	l32i	a6, a1, 636
	movi	a8, 634
	add.n	a8, a1, a8
	l16ui	a8, a8, 0
	movi	a11, 633
	add.n	a11, a1, a11
	l8ui	a11, a11, 0
	l32i.n	a12, a1, 44
	j	.LBB19_180
.LBB19_135:
	addi	a11, a1, 56
	add.n	a8, a11, a8
	movi.n	a9, 2
	s8i	a9, a8, 0
	movi	a12, 576
	l32r	a8, .LCPI19_53
	mov.n	a10, a5
	callx8	a8
	movi.n	a14, 4
	l32i	a10, a1, 588
	l32i	a6, a1, 584
	l32i.n	a12, a1, 44
	j	.LBB19_180
.LBB19_136:
	movi	a10, 538
	add.n	a10, a9, a10
	l8ui	a10, a10, 0
	s32i.n	a10, a1, 32
	movi	a10, 537
	add.n	a9, a9, a10
	l8ui	a9, a9, 0
	s32i.n	a9, a1, 36
	l32i	a9, a1, 604
	s32i.n	a9, a1, 40
	l32i	a9, a1, 600
	s32i.n	a9, a1, 48
	movi	a9, 569
	addi	a10, a1, 56
	add.n	a9, a10, a9
	l8ui	a13, a9, 0
	movi	a9, 147
	bltu	a13, a9, .LBB19_137
	j	.LBB19_174
.LBB19_137:
	_slli	a9, a13, 5
	l32i.n	a10, a1, 12
	add.n	a9, a10, a9
	l32i.n	a10, a9, 4
	l32i.n	a11, a9, 0
	and	a10, a11, a10
	bnei	a10, -1, .LBB19_138
	j	.LBB19_174
.LBB19_138:
	movi.n	a10, 1
	s32i.n	a10, a1, 52
	and	a10, a6, a10
	beqz	a10, .LBB19_194
	l32i.n	a12, a9, 24
	l32i	a14, a1, 68
	l32i	a11, a1, 64
	movi.n	a9, 0
	l32r	a4, .LCPI19_11
	j	.LBB19_141
.LBB19_140:
	addi	a9, a9, 32
	l32r	a10, .LCPI19_12
	bne	a9, a10, .LBB19_141
	j	.LBB19_152
.LBB19_141:
	add.n	a10, a3, a9
	add.n	a15, a10, a4
	l8ui	a15, a15, 0
	beqi	a15, 2, .LBB19_140
	l32r	a15, .LCPI19_39
	add.n	a15, a10, a15
	l8ui	a15, a15, 0
	bne	a15, a13, .LBB19_140
	l32r	a15, .LCPI19_40
	add.n	a15, a10, a15
	l32i.n	a15, a15, 0
	bne	a15, a12, .LBB19_140
	l32r	a15, .LCPI19_41
	add.n	a15, a10, a15
	l32i.n	a15, a15, 0
	xor	a15, a15, a14
	l32r	a7, .LCPI19_42
	add.n	a7, a10, a7
	l32i.n	a7, a7, 0
	xor	a7, a7, a11
	or	a15, a7, a15
	bnez	a15, .LBB19_140
	l32r	a9, .LCPI19_10
	add.n	a9, a10, a9
	l32i.n	a6, a9, 0
	movi.n	a10, 0
	l32r	a4, .LCPI19_10
	l32r	a15, .LCPI19_11
	j	.LBB19_148
.LBB19_146:
	addi	a7, a1, 56
	add.n	a8, a7, a8
	movi.n	a9, 2
	s8i	a9, a8, 0
	movi	a12, 576
	l32r	a8, .LCPI19_33
	mov.n	a10, a5
	mov.n	a11, a7
	callx8	a8
	movi	a8, 569
	add.n	a8, a7, a8
	l8ui	a11, a8, 0
	movi.n	a14, 5
	l32i.n	a12, a1, 44
	j	.LBB19_180
.LBB19_147:
	addi	a10, a10, 32
	l32r	a9, .LCPI19_12
	bne	a10, a9, .LBB19_148
	j	.LBB19_174
.LBB19_148:
	add.n	a7, a3, a10
	add.n	a9, a7, a15
	l8ui	a9, a9, 0
	beqi	a9, 2, .LBB19_147
	add.n	a9, a7, a4
	l32i.n	a9, a9, 0
	bne	a9, a6, .LBB19_147
	l32r	a9, .LCPI19_11
	add.n	a9, a7, a9
	l8ui	a9, a9, 0
	bnei	a9, 2, .LBB19_151
	j	.LBB19_198
.LBB19_151:
	l32r	a9, .LCPI19_40
	add.n	a9, a7, a9
	movi.n	a10, 0
	s32i.n	a10, a9, 0
.LBB19_152:
	movi.n	a4, 0
	l32r	a9, .LCPI19_11
	j	.LBB19_154
.LBB19_153:
	addi	a4, a4, 32
	l32r	a10, .LCPI19_12
	beq	a4, a10, .LBB19_161
.LBB19_154:
	add.n	a10, a3, a4
	add.n	a15, a10, a9
	l8ui	a15, a15, 0
	beqi	a15, 2, .LBB19_153
	l32r	a15, .LCPI19_39
	add.n	a15, a10, a15
	l8ui	a15, a15, 0
	bne	a15, a13, .LBB19_153
	l32r	a15, .LCPI19_40
	add.n	a15, a10, a15
	l32i.n	a15, a15, 0
	bne	a15, a12, .LBB19_153
	l32r	a15, .LCPI19_41
	add.n	a15, a10, a15
	l32i.n	a15, a15, 0
	xor	a15, a15, a14
	l32r	a7, .LCPI19_42
	add.n	a10, a10, a7
	l32i.n	a10, a10, 0
	xor	a10, a10, a11
	or	a10, a10, a15
	bnez	a10, .LBB19_153
	j	.LBB19_174
.LBB19_158:
	movi.n	a8, 1
	and	a8, a6, a8
	beqz	a8, .LBB19_164
	l32i	a13, a1, 68
	l32i	a12, a1, 64
	l32r	a8, .LCPI19_80
	mov.n	a10, a3
	callx8	a8
	movi	a14, 255
	and	a8, a10, a14
	beq	a8, a14, .LBB19_160
	j	.LBB19_174
.LBB19_160:
	l32i.n	a12, a1, 44
	j	.LBB19_180
.LBB19_161:
	movi.n	a9, 0
	l32r	a10, .LCPI19_11
.LBB19_162:
	add.n	a4, a3, a9
	add.n	a15, a4, a10
	l8ui	a15, a15, 0
	beqi	a15, 2, .LBB19_167
	addi	a9, a9, 32
	l32r	a15, .LCPI19_12
	bne	a9, a15, .LBB19_162
	j	.LBB19_174
.LBB19_164:
	l32i.n	a14, a1, 52
	l32i.n	a12, a1, 44
	j	.LBB19_180
.LBB19_165:
	l32r	a10, .LCPI19_81
	l32r	a8, .LCPI19_82
	callx8	a8
.LBB19_166:
	movi.n	a10, 0
	movi.n	a12, 32
	l32r	a13, .LCPI19_76
	l32r	a8, .LCPI19_77
	callx8	a8
.LBB19_167:
	l32r	a9, .LCPI19_65
	add.n	a9, a3, a9
	l32i.n	a6, a9, 0
	bnei	a6, -1, .LBB19_168
	j	.LBB19_174
.LBB19_168:
	l32r	a9, .LCPI19_65
	add.n	a9, a3, a9
	addi.n	a10, a6, 1
	s32i.n	a10, a9, 0
	movi.n	a9, 0
	j	.LBB19_170
.LBB19_169:
	add.n	a9, a9, a2
	l32r	a10, .LCPI19_45
	bne	a9, a10, .LBB19_170
	j	.LBB19_174
.LBB19_170:
	add.n	a10, a3, a9
	l32i.n	a15, a10, 0
	l32i.n	a7, a1, 52
	and	a15, a15, a7
	beqz	a15, .LBB19_169
	l32i.n	a15, a10, 12
	xor	a15, a15, a14
	l32i.n	a7, a10, 8
	xor	a7, a7, a11
	or	a15, a7, a15
	bnez	a15, .LBB19_169
	l32i	a9, a10, 212
	mov.n	a15, a6
	bnei	a9, -1, .LBB19_173
	j	.LBB19_174
.LBB19_173:
	addi.n	a9, a9, 1
	s32i	a9, a10, 212
	l32r	a9, .LCPI19_66
	add.n	a9, a4, a9
	l32i.n	a10, a1, 32
	s8i	a10, a9, 0
	l32r	a9, .LCPI19_11
	add.n	a9, a4, a9
	l32i.n	a10, a1, 36
	s8i	a10, a9, 0
	l32r	a9, .LCPI19_13
	add.n	a9, a4, a9
	movi.n	a10, 17
	s8i	a10, a9, 0
	l32r	a9, .LCPI19_39
	add.n	a9, a4, a9
	s8i	a13, a9, 0
	l32r	a9, .LCPI19_67
	add.n	a9, a4, a9
	l32r	a10, .LCPI19_68
	s32i.n	a10, a9, 0
	l32r	a9, .LCPI19_40
	add.n	a9, a4, a9
	s32i.n	a12, a9, 0
	l32r	a9, .LCPI19_10
	add.n	a9, a4, a9
	s32i.n	a15, a9, 0
	l32r	a9, .LCPI19_69
	add.n	a9, a4, a9
	l32i.n	a10, a1, 40
	s32i.n	a10, a9, 0
	l32r	a9, .LCPI19_70
	add.n	a9, a4, a9
	l32i.n	a10, a1, 48
	s32i.n	a10, a9, 0
	l32r	a9, .LCPI19_41
	add.n	a9, a4, a9
	s32i.n	a14, a9, 0
	l32r	a9, .LCPI19_42
	add.n	a9, a4, a9
	s32i.n	a11, a9, 0
	addi	a11, a1, 56
	add.n	a8, a11, a8
	movi.n	a9, 2
	s8i	a9, a8, 0
	l32i.n	a8, a1, 52
	s32i	a8, a1, 584
	s32i	a15, a1, 588
	movi	a12, 576
	l32r	a8, .LCPI19_71
	mov.n	a10, a5
	callx8	a8
	movi.n	a14, 3
	j	.LBB19_178
.LBB19_174:
	l32i.n	a2, a1, 44
.LBB19_175:
	movi	a8, 255
	s8i	a8, a2, 0
	retw.n
.LBB19_176:
	movi.n	a9, 2
	or	a8, a8, a9
	l32r	a9, .LCPI19_13
	add.n	a9, a4, a9
	s8i	a8, a9, 0
	movi.n	a14, 0
	j	.LBB19_178
.LBB19_177:
	l32r	a10, .LCPI19_13
	add.n	a10, a4, a10
	movi	a11, 231
	and	a8, a8, a11
	or	a8, a8, a9
	s8i	a8, a10, 0
	movi.n	a14, 2
.LBB19_178:
	l32i.n	a12, a1, 44
	j	.LBB19_180
.LBB19_179:
	or	a8, a8, a9
	l32r	a9, .LCPI19_13
	add.n	a9, a4, a9
	s8i	a8, a9, 0
	l32i.n	a12, a1, 44
	l32i.n	a6, a1, 4
	mov.n	a14, a7
.LBB19_180:
	s32i.n	a9, a12, 12
	s32i.n	a10, a12, 8
	s32i.n	a6, a12, 4
	s16i	a8, a12, 2
	s8i	a11, a12, 1
	s8i	a14, a12, 0
	retw.n
.LBB19_181:
	l32r	a10, .LCPI19_18
	l32r	a8, .LCPI19_19
	callx8	a8
.LBB19_182:
	l32r	a10, .LCPI19_54
	l32r	a8, .LCPI19_55
	callx8	a8
.LBB19_183:
	l32r	a10, .LCPI19_73
	l32r	a8, .LCPI19_74
	callx8	a8
.LBB19_184:
	l32r	a10, .LCPI19_8
	l32r	a8, .LCPI19_9
	callx8	a8
.LBB19_185:
	l32r	a10, .LCPI19_51
	l32r	a8, .LCPI19_52
	callx8	a8
.LBB19_186:
	l32r	a10, .LCPI19_36
	l32r	a8, .LCPI19_37
	callx8	a8
.LBB19_187:
	l32r	a10, .LCPI19_16
	l32r	a8, .LCPI19_17
	callx8	a8
.LBB19_188:
	l32r	a10, .LCPI19_31
	l32r	a8, .LCPI19_32
	callx8	a8
.LBB19_189:
	l32r	a10, .LCPI19_21
	l32r	a8, .LCPI19_22
	callx8	a8
.LBB19_190:
	l32r	a10, .LCPI19_28
	l32r	a8, .LCPI19_29
	callx8	a8
.LBB19_191:
	l32r	a10, .LCPI19_25
	l32r	a8, .LCPI19_26
	callx8	a8
.LBB19_192:
	l32r	a10, .LCPI19_58
	l32r	a8, .LCPI19_59
	callx8	a8
.LBB19_193:
	movi.n	a11, 16
	l32r	a12, .LCPI19_1
	l32r	a8, .LCPI19_2
	callx8	a8
.LBB19_194:
	l32r	a10, .LCPI19_61
	l32r	a8, .LCPI19_62
	callx8	a8
.LBB19_195:
	movi.n	a11, 16
	l32r	a12, .LCPI19_78
	l32r	a8, .LCPI19_79
	callx8	a8
.LBB19_196:
	movi	a11, 147
	l32r	a12, .LCPI19_49
	l32r	a8, .LCPI19_50
	callx8	a8
.LBB19_197:
	movi.n	a11, 32
	l32r	a12, .LCPI19_34
	l32r	a8, .LCPI19_35
	callx8	a8
.LBB19_198:
	l32r	a10, .LCPI19_63
	l32r	a8, .LCPI19_64
	callx8	a8
.LBB19_199:
	movi.n	a11, 32
	l32r	a12, .LCPI19_46
	l32r	a8, .LCPI19_47
	callx8	a8
.Lfunc_end19:
	.size	wanted_instances_next, .Lfunc_end19-wanted_instances_next
	.section	.rodata.wanted_instances_next,"a",@progbits
	.p2align	2, 0x0
.LJTI19_0:
	.word	.LBB19_7
	.word	.LBB19_45
	.word	.LBB19_20
	.word	.LBB19_33
	.word	.LBB19_9

	.literal_position
	.literal .LCPI20_0, 19976
	.literal .LCPI20_1, 33926
	.literal .LCPI20_2, 33925
	.literal .LCPI20_3, 33922
	.literal .LCPI20_4, 65535
	.literal .LCPI20_5, 33916
	.literal .LCPI20_6, 33924
	.literal .LCPI20_7, 33912
	.literal .LCPI20_8, _RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E10referencedCsegRPBNWAOX8_27wanted_instance_owner_check
	.literal .LCPI20_9, 24576
	.section	.rodata.wanted_instances_next,"a",@progbits
	.section	.text.wanted_instances_next_releasable,"ax",@progbits
	.global	wanted_instances_next_releasable
	.p2align	2
	.type	wanted_instances_next_releasable,@function
wanted_instances_next_releasable:
	entry	a1, 48
	mov.n	a7, a2
	l32r	a8, .LCPI20_0
	add.n	a8, a7, a8
	s32i.n	a8, a1, 8
	movi.n	a5, 0
	movi	a4, 120
	l32r	a6, .LCPI20_8
	movi.n	a8, 1
	s32i.n	a8, a1, 0
	movi	a2, 146
	s32i.n	a5, a1, 4
	j	.LBB20_3
.LBB20_1:
	l32r	a9, .LCPI20_7
	add.n	a8, a8, a9
	l32i.n	a3, a8, 0
	mov.n	a10, a7
	mov.n	a11, a3
	callx8	a6
	beqz	a10, .LBB20_11
.LBB20_2:
	addi	a5, a5, 32
	l32r	a8, .LCPI20_9
	beq	a5, a8, .LBB20_10
.LBB20_3:
	add.n	a8, a7, a5
	l32r	a9, .LCPI20_1
	add.n	a9, a8, a9
	l8ui	a9, a9, 0
	beqi	a9, 2, .LBB20_2
	l32r	a9, .LCPI20_2
	add.n	a9, a8, a9
	l8ui	a9, a9, 0
	and	a9, a9, a4
	bnei	a9, 8, .LBB20_2
	l32r	a9, .LCPI20_3
	add.n	a9, a8, a9
	l16ui	a9, a9, 0
	l32r	a10, .LCPI20_4
	and	a9, a9, a10
	bnez	a9, .LBB20_2
	l32r	a9, .LCPI20_5
	add.n	a9, a8, a9
	l32i.n	a9, a9, 0
	beqz	a9, .LBB20_1
	l32r	a10, .LCPI20_6
	add.n	a10, a8, a10
	l8ui	a10, a10, 0
	bltu	a2, a10, .LBB20_2
	_slli	a10, a10, 5
	l32i.n	a11, a1, 8
	add.n	a10, a11, a10
	l32i.n	a11, a10, 4
	l32i.n	a12, a10, 0
	and	a11, a12, a11
	beqi	a11, -1, .LBB20_2
	l32i.n	a10, a10, 24
	bne	a10, a9, .LBB20_1
	j	.LBB20_2
.LBB20_10:
	l32i.n	a2, a1, 4
	retw.n
.LBB20_11:
	l32i.n	a2, a1, 0
	retw.n
.Lfunc_end20:
	.size	wanted_instances_next_releasable, .Lfunc_end20-wanted_instances_next_releasable

	.literal_position
	.literal .LCPI21_0, 2147483647
	.literal .LCPI21_1, 1048575
	.literal .LCPI21_2, 2146435072
	.literal .LCPI21_3, -1048576
	.literal .LCPI21_4, 2145386496
	.literal .LCPI21_5, 19980
	.literal .LCPI21_6, 19976
	.section	.text.wanted_instances_next_releasable,"ax",@progbits
	.section	.text.wanted_instances_register,"ax",@progbits
	.global	wanted_instances_register
	.p2align	2
	.type	wanted_instances_register,@function
wanted_instances_register:
	entry	a1, 48
	movi	a8, 255
	and	a11, a3, a8
	movi.n	a10, 0
	movi	a8, 146
	bgeu	a8, a11, .LBB21_2
	mov.n	a8, a10
	mov.n	a2, a8
	retw.n
.LBB21_2:
	l32i.n	a8, a4, 0
	movi.n	a12, 1
	and	a8, a8, a12
	beqz	a8, .LBB21_17
	s32i.n	a12, a1, 0
	l32i.n	a14, a4, 8
	movi.n	a8, 0
	mov.n	a9, a12
	beq	a14, a8, .LBB21_5
	mov.n	a9, a8
.LBB21_5:
	l32i.n	a6, a4, 12
	l32r	a13, .LCPI21_0
	and	a13, a6, a13
	sub	a7, a13, a9
	l32r	a3, .LCPI21_1
	mov.n	a9, a12
	bltu	a7, a3, .LBB21_6
	j	.LBB21_20
.LBB21_6:
	mov.n	a15, a12
	bne	a14, a8, .LBB21_7
	j	.LBB21_21
.LBB21_7:
	mov.n	a5, a15
	beq	a7, a3, .LBB21_8
	j	.LBB21_22
.LBB21_8:
	mov.n	a7, a12
	blt	a6, a8, .LBB21_10
.LBB21_9:
	mov.n	a7, a8
.LBB21_10:
	l32r	a6, .LCPI21_2
	xor	a9, a13, a6
	or	a14, a14, a9
	mov.n	a9, a12
	beq	a14, a8, .LBB21_11
	j	.LBB21_23
.LBB21_11:
	and	a5, a5, a7
	mov.n	a14, a12
	blt	a6, a13, .LBB21_12
	j	.LBB21_24
.LBB21_12:
	or	a9, a5, a9
	beq	a13, a6, .LBB21_14
.LBB21_13:
	mov.n	a15, a14
.LBB21_14:
	or	a9, a9, a15
	l32r	a14, .LCPI21_3
	add.n	a13, a13, a14
	l32r	a14, .LCPI21_4
	bltu	a13, a14, .LBB21_16
	mov.n	a12, a8
.LBB21_16:
	and	a12, a12, a7
	or	a9, a9, a12
	l32i.n	a12, a1, 0
	bnez	a9, .LBB21_18
.LBB21_17:
	_slli	a8, a11, 5
	add.n	a8, a2, a8
	l32r	a9, .LCPI21_5
	add.n	a9, a8, a9
	l32i.n	a9, a9, 0
	l32r	a11, .LCPI21_6
	add.n	a11, a8, a11
	l32i.n	a8, a11, 0
	and	a9, a8, a9
	mov.n	a8, a10
	beqi	a9, -1, .LBB21_19
.LBB21_18:
	mov.n	a2, a8
	retw.n
.LBB21_19:
	l32i.n	a8, a4, 20
	s32i.n	a8, a11, 20
	l32i.n	a8, a4, 16
	s32i.n	a8, a11, 16
	l32i.n	a8, a4, 12
	s32i.n	a8, a11, 12
	l32i.n	a8, a4, 8
	s32i.n	a8, a11, 8
	l32i.n	a8, a4, 4
	s32i.n	a8, a11, 4
	l32i.n	a8, a4, 0
	s32i.n	a8, a11, 0
	s32i.n	a12, a11, 24
	mov.n	a8, a12
	mov.n	a2, a8
	retw.n
.LBB21_20:
	mov.n	a9, a8
	mov.n	a15, a12
	beq	a14, a8, .LBB21_21
	j	.LBB21_7
.LBB21_21:
	mov.n	a15, a8
	mov.n	a5, a15
	bne	a7, a3, .LBB21_22
	j	.LBB21_8
.LBB21_22:
	mov.n	a5, a9
	mov.n	a7, a12
	blt	a6, a8, .LBB21_25
	j	.LBB21_9
.LBB21_25:
	j	.LBB21_10
.LBB21_23:
	mov.n	a9, a8
	and	a5, a5, a7
	mov.n	a14, a12
	bge	a6, a13, .LBB21_24
	j	.LBB21_12
.LBB21_24:
	mov.n	a14, a8
	or	a9, a5, a9
	beq	a13, a6, .LBB21_26
	j	.LBB21_13
.LBB21_26:
	j	.LBB21_14
.Lfunc_end21:
	.size	wanted_instances_register, .Lfunc_end21-wanted_instances_register

	.literal_position
	.literal .LCPI22_0, 33912
	.literal .LCPI22_1, 33926
	.literal .LCPI22_2, 24576
	.literal .LCPI22_3, 33900
	.literal .LCPI22_4, 33896
	.literal .LCPI22_5, 33924
	.literal .LCPI22_6, 33920
	.literal .LCPI22_7, 33916
	.literal .LCPI22_8, 33925
	.literal .LCPI22_9, 33922
	.literal .LCPI22_10, 65535
	.literal .LCPI22_11, 19980
	.literal .LCPI22_12, 19976
	.literal .LCPI22_13, _RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E10referencedCsegRPBNWAOX8_27wanted_instance_owner_check
	.literal .LCPI22_14, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.40
	.literal .LCPI22_15, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI22_16, 13832
	.literal .LCPI22_17, 13824
	.literal .LCPI22_18, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.39
	.literal .LCPI22_19, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.section	.text.wanted_instances_register,"ax",@progbits
	.section	.text.wanted_instances_release,"ax",@progbits
	.global	wanted_instances_release
	.p2align	2
	.type	wanted_instances_release,@function
wanted_instances_release:
	entry	a1, 48
	mov.n	a7, a2
	movi.n	a2, 0
	l32r	a8, .LCPI22_0
	l32r	a9, .LCPI22_1
	mov.n	a10, a2
	j	.LBB22_2
.LBB22_1:
	addi	a10, a10, 32
	l32r	a11, .LCPI22_2
	bne	a10, a11, .LBB22_2
	j	.LBB22_26
.LBB22_2:
	add.n	a5, a7, a10
	add.n	a11, a5, a9
	l8ui	a11, a11, 0
	beqi	a11, 2, .LBB22_1
	add.n	a11, a5, a8
	l32i.n	a11, a11, 0
	bne	a11, a3, .LBB22_1
	l32r	a8, .LCPI22_1
	add.n	a8, a5, a8
	l8ui	a8, a8, 0
	bnei	a8, 2, .LBB22_5
	j	.LBB22_27
.LBB22_5:
	l32r	a8, .LCPI22_8
	add.n	a8, a5, a8
	l8ui	a8, a8, 0
	movi	a9, 120
	and	a8, a8, a9
	beqi	a8, 8, .LBB22_6
	j	.LBB22_26
.LBB22_6:
	l32r	a8, .LCPI22_9
	add.n	a8, a5, a8
	l16ui	a8, a8, 0
	l32r	a9, .LCPI22_10
	and	a8, a8, a9
	bnez	a8, .LBB22_26
	l32r	a8, .LCPI22_3
	add.n	a8, a5, a8
	l32i.n	a4, a8, 0
	l32r	a8, .LCPI22_4
	add.n	a8, a5, a8
	l32i.n	a13, a8, 0
	l32r	a8, .LCPI22_6
	add.n	a8, a5, a8
	l16ui	a6, a8, 0
	l32r	a8, .LCPI22_7
	add.n	a8, a5, a8
	l32i.n	a8, a8, 0
	beqz	a8, .LBB22_11
	l32r	a9, .LCPI22_5
	add.n	a9, a5, a9
	l8ui	a9, a9, 0
	movi	a10, 146
	bgeu	a10, a9, .LBB22_9
	j	.LBB22_26
.LBB22_9:
	_slli	a9, a9, 5
	add.n	a9, a7, a9
	l32r	a10, .LCPI22_11
	add.n	a10, a9, a10
	l32i.n	a10, a10, 0
	l32r	a11, .LCPI22_12
	add.n	a9, a9, a11
	l32i.n	a11, a9, 0
	and	a10, a11, a10
	bnei	a10, -1, .LBB22_10
	j	.LBB22_26
.LBB22_10:
	l32i.n	a9, a9, 24
	bne	a9, a8, .LBB22_11
	j	.LBB22_26
.LBB22_11:
	s32i.n	a13, a1, 0
	l32r	a8, .LCPI22_13
	mov.n	a10, a7
	mov.n	a11, a3
	callx8	a8
	bnez	a10, .LBB22_26
	l32r	a9, .LCPI22_10
	movi.n	a8, 1
	l32i.n	a15, a1, 0
	beq	a6, a9, .LBB22_17
	movi	a9, 127
	bltu	a9, a6, .LBB22_28
	movi.n	a9, 48
	mull	a9, a6, a9
	add.n	a9, a7, a9
	l32r	a10, .LCPI22_16
	add.n	a9, a9, a10
	l32i.n	a10, a9, 0
	and	a10, a10, a8
	beqz	a10, .LBB22_26
	l32i.n	a10, a9, 40
	bne	a10, a3, .LBB22_26
	movi.n	a10, 0
	s32i.n	a10, a9, 4
	s32i.n	a10, a9, 0
.LBB22_17:
	movi.n	a2, 0
	movi	a10, 216
	mov.n	a11, a2
	j	.LBB22_19
.LBB22_18:
	add.n	a11, a11, a10
	l32r	a9, .LCPI22_17
	beq	a11, a9, .LBB22_26
.LBB22_19:
	add.n	a9, a7, a11
	l32i.n	a12, a9, 0
	and	a12, a12, a8
	beqz	a12, .LBB22_18
	l32i.n	a12, a9, 12
	l32i.n	a13, a9, 8
	xor	a13, a13, a15
	xor	a12, a12, a4
	or	a12, a13, a12
	bnez	a12, .LBB22_18
	l32i.n	a10, a9, 0
	and	a10, a10, a8
	beqz	a10, .LBB22_26
	l32i	a10, a9, 212
	bnei	a10, 1, .LBB22_24
	movi.n	a10, 0
	s32i.n	a10, a9, 4
	s32i.n	a10, a9, 0
	j	.LBB22_25
.LBB22_24:
	addi.n	a10, a10, -1
	s32i	a10, a9, 212
.LBB22_25:
	l32r	a9, .LCPI22_1
	add.n	a9, a5, a9
	movi.n	a10, 2
	s8i	a10, a9, 0
	mov.n	a2, a8
.LBB22_26:
	retw.n
.LBB22_27:
	l32r	a10, .LCPI22_18
	l32r	a8, .LCPI22_19
	callx8	a8
.LBB22_28:
	movi	a11, 128
	l32r	a12, .LCPI22_14
	l32r	a8, .LCPI22_15
	mov.n	a10, a6
	callx8	a8
.Lfunc_end22:
	.size	wanted_instances_release, .Lfunc_end22-wanted_instances_release

	.literal_position
	.literal .LCPI23_0, 33912
	.literal .LCPI23_1, 33926
	.literal .LCPI23_2, 24576
	.literal .LCPI23_3, 33922
	.literal .LCPI23_4, 65535
	.literal .LCPI23_5, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.36
	.literal .LCPI23_6, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.section	.text.wanted_instances_release,"ax",@progbits
	.section	.text.wanted_instances_retain,"ax",@progbits
	.global	wanted_instances_retain
	.p2align	2
	.type	wanted_instances_retain,@function
wanted_instances_retain:
	entry	a1, 32
	mov.n	a8, a2
	movi.n	a2, 0
	l32r	a10, .LCPI23_0
	l32r	a11, .LCPI23_1
	mov.n	a12, a2
	j	.LBB23_2
.LBB23_1:
	addi	a12, a12, 32
	l32r	a9, .LCPI23_2
	beq	a12, a9, .LBB23_7
.LBB23_2:
	add.n	a9, a8, a12
	add.n	a13, a9, a11
	l8ui	a13, a13, 0
	beqi	a13, 2, .LBB23_1
	add.n	a13, a9, a10
	l32i.n	a13, a13, 0
	bne	a13, a3, .LBB23_1
	l32r	a8, .LCPI23_1
	add.n	a8, a9, a8
	l8ui	a8, a8, 0
	beqi	a8, 2, .LBB23_8
	l32r	a8, .LCPI23_3
	add.n	a8, a9, a8
	l16ui	a8, a8, 0
	l32r	a10, .LCPI23_4
	beq	a8, a10, .LBB23_7
	l32r	a10, .LCPI23_3
	add.n	a9, a9, a10
	addi.n	a8, a8, 1
	s16i	a8, a9, 0
	movi.n	a2, 1
.LBB23_7:
	retw.n
.LBB23_8:
	l32r	a10, .LCPI23_5
	l32r	a8, .LCPI23_6
	callx8	a8
.Lfunc_end23:
	.size	wanted_instances_retain, .Lfunc_end23-wanted_instances_retain

	.literal_position
	.literal .LCPI24_0, _RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12begin_signalCsegRPBNWAOX8_27wanted_instance_owner_check
	.literal .LCPI24_1, _RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12begin_signalCsegRPBNWAOX8_27wanted_instance_owner_check
	.literal .LCPI24_2, _RNvMs0_NtCsjJ35ykBksse_12wanted_round22presentation_instancesINtB5_9InstancesKj300_Kj40_Kj80_Kj10_E12begin_signalCsegRPBNWAOX8_27wanted_instance_owner_check
	.literal .LCPI24_3, 33912
	.literal .LCPI24_4, 33926
	.literal .LCPI24_5, 24576
	.literal .LCPI24_6, 33924
	.literal .LCPI24_7, 33925
	.literal .LCPI24_8, 58480
	.literal .LCPI24_9, 58472
	.literal .LCPI24_10, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.27
	.literal .LCPI24_11, _RNvNtCsl0oeNk2RCTH_4core9panicking18panic_bounds_check
	.literal .LCPI24_12, 25196
	.literal .LCPI24_13, 25192
	.literal .LCPI24_14, 25180
	.literal .LCPI24_15, 25176
	.literal .LCPI24_16, 25164
	.literal .LCPI24_17, 25160
	.literal .LCPI24_18, 25148
	.literal .LCPI24_19, 25144
	.literal .LCPI24_20, 25132
	.literal .LCPI24_21, 25128
	.literal .LCPI24_22, 25116
	.literal .LCPI24_23, 25112
	.literal .LCPI24_24, 25100
	.literal .LCPI24_25, 25096
	.literal .LCPI24_26, 25084
	.literal .LCPI24_27, 25080
	.literal .LCPI24_28, 25068
	.literal .LCPI24_29, 25064
	.literal .LCPI24_30, 25052
	.literal .LCPI24_31, 25048
	.literal .LCPI24_32, 25036
	.literal .LCPI24_33, 25032
	.literal .LCPI24_34, 25020
	.literal .LCPI24_35, 25016
	.literal .LCPI24_36, 25004
	.literal .LCPI24_37, 25000
	.literal .LCPI24_38, 24988
	.literal .LCPI24_39, 24984
	.literal .LCPI24_40, 24972
	.literal .LCPI24_41, 24968
	.literal .LCPI24_42, 24956
	.literal .LCPI24_43, 24952
	.literal .LCPI24_44, 24940
	.literal .LCPI24_45, 24936
	.literal .LCPI24_46, 24924
	.literal .LCPI24_47, 24920
	.literal .LCPI24_48, 24908
	.literal .LCPI24_49, 24904
	.literal .LCPI24_50, 24892
	.literal .LCPI24_51, 24888
	.literal .LCPI24_52, 24876
	.literal .LCPI24_53, 24872
	.literal .LCPI24_54, 24860
	.literal .LCPI24_55, 24856
	.literal .LCPI24_56, 24844
	.literal .LCPI24_57, 24840
	.literal .LCPI24_58, 24828
	.literal .LCPI24_59, 24824
	.literal .LCPI24_60, 24812
	.literal .LCPI24_61, 24808
	.literal .LCPI24_62, 24796
	.literal .LCPI24_63, 24792
	.literal .LCPI24_64, 24780
	.literal .LCPI24_65, 24776
	.literal .LCPI24_66, 24764
	.literal .LCPI24_67, 24760
	.literal .LCPI24_68, 24748
	.literal .LCPI24_69, 24744
	.literal .LCPI24_70, 24732
	.literal .LCPI24_71, 24728
	.literal .LCPI24_72, 24716
	.literal .LCPI24_73, 24712
	.literal .LCPI24_74, 24700
	.literal .LCPI24_75, 24696
	.literal .LCPI24_76, 24684
	.literal .LCPI24_77, 24680
	.literal .LCPI24_78, 25250
	.literal .LCPI24_79, 25249
	.literal .LCPI24_80, 25248
	.literal .LCPI24_81, 25244
	.literal .LCPI24_82, 25240
	.literal .LCPI24_83, 25236
	.literal .LCPI24_84, 25232
	.literal .LCPI24_85, 25216
	.literal .LCPI24_86, 25212
	.literal .LCPI24_87, 25208
	.literal .LCPI24_88, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.35
	.literal .LCPI24_89, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.section	.text.wanted_instances_retain,"ax",@progbits
	.section	.text.wanted_instances_signal,"ax",@progbits
	.global	wanted_instances_signal
	.p2align	2
	.type	wanted_instances_signal,@function
wanted_instances_signal:
	entry	a1, 48
	movi	a8, 255
	and	a8, a4, a8
	beqz	a8, .LBB24_5
	beqi	a8, 1, .LBB24_4
	bnei	a8, 2, .LBB24_7
	addi	a10, a1, 0
	movi.n	a13, 2
	l32r	a8, .LCPI24_0
	j	.LBB24_6
.LBB24_4:
	addi	a10, a1, 0
	movi.n	a13, 1
	l32r	a8, .LCPI24_1
	j	.LBB24_6
.LBB24_5:
	addi	a10, a1, 0
	movi.n	a13, 0
	l32r	a8, .LCPI24_2
.LBB24_6:
	mov.n	a11, a2
	mov.n	a12, a3
	callx8	a8
	j	.LBB24_18
.LBB24_7:
	movi.n	a8, 1
	movi.n	a9, 0
	l32r	a10, .LCPI24_3
	l32r	a12, .LCPI24_4
	j	.LBB24_9
.LBB24_8:
	addi	a9, a9, 32
	l32r	a11, .LCPI24_5
	bne	a9, a11, .LBB24_9
	j	.LBB24_17
.LBB24_9:
	add.n	a11, a2, a9
	add.n	a13, a11, a12
	l8ui	a13, a13, 0
	beqi	a13, 2, .LBB24_8
	add.n	a13, a11, a10
	l32i.n	a13, a13, 0
	bne	a13, a3, .LBB24_8
	l32r	a9, .LCPI24_4
	add.n	a9, a11, a9
	l8ui	a9, a9, 0
	bnei	a9, 2, .LBB24_12
	j	.LBB24_19
.LBB24_12:
	l32r	a9, .LCPI24_7
	add.n	a9, a11, a9
	l8ui	a9, a9, 0
	movi.n	a10, 64
	and	a9, a9, a10
	beqz	a9, .LBB24_17
	l32r	a9, .LCPI24_9
	add.n	a9, a2, a9
	l32i.n	a10, a9, 0
	bnei	a10, 16, .LBB24_14
	j	.LBB24_17
.LBB24_14:
	l32r	a9, .LCPI24_8
	add.n	a9, a2, a9
	l32i.n	a9, a9, 0
	bnei	a9, -1, .LBB24_15
	j	.LBB24_17
.LBB24_15:
	l32r	a8, .LCPI24_6
	add.n	a8, a11, a8
	l8ui	a11, a8, 0
	l32r	a8, .LCPI24_8
	add.n	a8, a2, a8
	addi.n	a12, a9, 1
	s32i.n	a12, a8, 0
	movi.n	a8, 15
	bgeu	a8, a10, .LBB24_16
	j	.LBB24_20
.LBB24_16:
	movi	a8, 576
	mull	a8, a10, a8
	add.n	a10, a2, a8
	l32r	a8, .LCPI24_12
	add.n	a12, a10, a8
	movi.n	a8, 0
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_13
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_14
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_15
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_16
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_17
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_18
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_19
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_20
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_21
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_22
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_23
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_24
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_25
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_26
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_27
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_28
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_29
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_30
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_31
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_32
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_33
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_34
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_35
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_36
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_37
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_38
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_39
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_40
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_41
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_42
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_43
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_44
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_45
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_46
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_47
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_48
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_49
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_50
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_51
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_52
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_53
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_54
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_55
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_56
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_57
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_58
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_59
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_60
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_61
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_62
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_63
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_64
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_65
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_66
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_67
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_68
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_69
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_70
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_71
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_72
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_73
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_74
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_75
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_76
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_77
	add.n	a12, a10, a12
	s32i.n	a8, a12, 0
	l32r	a12, .LCPI24_78
	add.n	a12, a10, a12
	s8i	a8, a12, 0
	l32r	a12, .LCPI24_79
	add.n	a12, a10, a12
	s8i	a11, a12, 0
	l32r	a11, .LCPI24_80
	add.n	a11, a10, a11
	movi.n	a12, 1
	s8i	a12, a11, 0
	l32r	a11, .LCPI24_81
	add.n	a11, a10, a11
	s32i.n	a8, a11, 0
	l32r	a11, .LCPI24_82
	add.n	a11, a10, a11
	s32i.n	a8, a11, 0
	l32r	a11, .LCPI24_83
	add.n	a11, a10, a11
	s32i.n	a8, a11, 0
	l32r	a11, .LCPI24_84
	add.n	a11, a10, a11
	s32i.n	a9, a11, 0
	l32r	a11, .LCPI24_85
	add.n	a11, a10, a11
	movi.n	a13, 4
	s8i	a13, a11, 0
	l32r	a11, .LCPI24_86
	add.n	a11, a10, a11
	s32i.n	a3, a11, 0
	l32r	a11, .LCPI24_87
	add.n	a10, a10, a11
	s32i.n	a12, a10, 0
	l32r	a10, .LCPI24_9
	add.n	a10, a2, a10
	l32i.n	a11, a10, 0
	addi.n	a11, a11, 1
	s32i.n	a11, a10, 0
	s32i.n	a9, a1, 4
.LBB24_17:
	s8i	a8, a1, 0
.LBB24_18:
	movi.n	a8, -1
	l8ui	a9, a1, 0
	xor	a8, a9, a8
	movi.n	a9, 1
	and	a2, a8, a9
	l32i.n	a3, a1, 4
	retw.n
.LBB24_19:
	l32r	a10, .LCPI24_88
	l32r	a8, .LCPI24_89
	callx8	a8
.LBB24_20:
	movi.n	a11, 16
	l32r	a12, .LCPI24_10
	l32r	a8, .LCPI24_11
	callx8	a8
.Lfunc_end24:
	.size	wanted_instances_signal, .Lfunc_end24-wanted_instances_signal

	.literal_position
	.literal .LCPI25_0, 33912
	.literal .LCPI25_1, 33926
	.literal .LCPI25_2, 24576
	.literal .LCPI25_3, 33922
	.literal .LCPI25_4, .Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.41
	.literal .LCPI25_5, _RNvNtCsl0oeNk2RCTH_4core6option13unwrap_failed
	.section	.text.wanted_instances_signal,"ax",@progbits
	.section	.text.wanted_instances_unretain,"ax",@progbits
	.global	wanted_instances_unretain
	.p2align	2
	.type	wanted_instances_unretain,@function
wanted_instances_unretain:
	entry	a1, 32
	mov.n	a8, a2
	movi.n	a2, 0
	l32r	a10, .LCPI25_0
	l32r	a11, .LCPI25_1
	mov.n	a12, a2
	j	.LBB25_2
.LBB25_1:
	addi	a12, a12, 32
	l32r	a9, .LCPI25_2
	beq	a12, a9, .LBB25_7
.LBB25_2:
	add.n	a9, a8, a12
	add.n	a13, a9, a11
	l8ui	a13, a13, 0
	beqi	a13, 2, .LBB25_1
	add.n	a13, a9, a10
	l32i.n	a13, a13, 0
	bne	a13, a3, .LBB25_1
	l32r	a8, .LCPI25_1
	add.n	a8, a9, a8
	l8ui	a8, a8, 0
	beqi	a8, 2, .LBB25_8
	l32r	a8, .LCPI25_3
	add.n	a8, a9, a8
	l16ui	a8, a8, 0
	beqz	a8, .LBB25_7
	l32r	a10, .LCPI25_3
	add.n	a9, a9, a10
	addi.n	a8, a8, -1
	s16i	a8, a9, 0
	movi.n	a2, 1
.LBB25_7:
	retw.n
.LBB25_8:
	l32r	a10, .LCPI25_4
	l32r	a8, .LCPI25_5
	callx8	a8
.Lfunc_end25:
	.size	wanted_instances_unretain, .Lfunc_end25-wanted_instances_unretain

	.section	.text.wanted_instances_view_bytes,"ax",@progbits
	.global	wanted_instances_view_bytes
	.p2align	2
	.type	wanted_instances_view_bytes,@function
wanted_instances_view_bytes:
	entry	a1, 32
	movi	a2, 96
	retw.n
.Lfunc_end26:
	.size	wanted_instances_view_bytes, .Lfunc_end26-wanted_instances_view_bytes

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.0,@object
	.section	.rodata.str1.1,"aMS",@progbits,1
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.0:
	.asciz	"/Users/xyz/Documents/Codex/2026-11-26/i-want-to-make-a-simulator/outputs/wanted-round/src/presentation_instances.rs"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.0, 116

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.1,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.1,"a",@progbits
	.p2align	2, 0x0
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.1:
	.word	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.0
	.asciz	"s\000\000\000\340\001\000\000\033\000\000"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.1, 16

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.2,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.2,"a",@progbits
	.p2align	2, 0x0
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.2:
	.word	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.0
	.asciz	"s\000\000\000\017\002\000\000\031\000\000"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.2, 16

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.3,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.3,"a",@progbits
	.p2align	2, 0x0
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.3:
	.word	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.0
	.asciz	"s\000\000\000\017\002\000\000(\000\000"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.3, 16

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.4,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.4,"a",@progbits
	.p2align	2, 0x0
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.4:
	.word	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.0
	.asciz	"s\000\000\000\027\002\000\000X\000\000"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.4, 16

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.5,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.5,"a",@progbits
	.p2align	2, 0x0
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.5:
	.word	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.0
	.asciz	"s\000\000\000\036\002\000\000K\000\000"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.5, 16

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.6,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.6,"a",@progbits
	.p2align	2, 0x0
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.6:
	.word	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.0
	.asciz	"s\000\000\000 \002\000\0006\000\000"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.6, 16

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.7,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.7,"a",@progbits
	.p2align	2, 0x0
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.7:
	.word	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.0
	.asciz	"s\000\000\000E\002\000\000X\000\000"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.7, 16

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.8,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.8,"a",@progbits
	.p2align	2, 0x0
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.8:
	.word	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.0
	.asciz	"s\000\000\000K\002\000\000>\000\000"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.8, 16

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.9,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.9,"a",@progbits
	.p2align	2, 0x0
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.9:
	.word	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.0
	.asciz	"s\000\000\000p\002\000\000\035\000\000"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.9, 16

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.10,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.10,"a",@progbits
	.p2align	2, 0x0
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.10:
	.word	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.0
	.asciz	"s\000\000\000y\002\000\000'\000\000"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.10, 16

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.11,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.11,"a",@progbits
	.p2align	2, 0x0
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.11:
	.word	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.0
	.asciz	"s\000\000\000y\002\000\0004\000\000"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.11, 16

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.12,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.12,"a",@progbits
	.p2align	2, 0x0
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.12:
	.word	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.0
	.asciz	"s\000\000\000\206\002\000\000!\000\000"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.12, 16

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.13,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.13,"a",@progbits
	.p2align	2, 0x0
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.13:
	.word	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.0
	.asciz	"s\000\000\000\206\002\000\000M\000\000"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.13, 16

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.14,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.14,"a",@progbits
	.p2align	2, 0x0
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.14:
	.word	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.0
	.asciz	"s\000\000\000\214\002\000\000&\000\000"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.14, 16

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.15,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.15,"a",@progbits
	.p2align	2, 0x0
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.15:
	.word	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.0
	.asciz	"s\000\000\000\223\002\000\000B\000\000"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.15, 16

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.16,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.16,"a",@progbits
	.p2align	2, 0x0
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.16:
	.word	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.0
	.asciz	"s\000\000\000\255\002\000\000B\000\000"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.16, 16

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.17,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.17,"a",@progbits
	.p2align	2, 0x0
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.17:
	.word	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.0
	.asciz	"s\000\000\000\270\002\000\0004\000\000"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.17, 16

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.18,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.18,"a",@progbits
	.p2align	2, 0x0
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.18:
	.word	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.0
	.asciz	"s\000\000\000\240\002\000\000B\000\000"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.18, 16

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.19,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.19,"a",@progbits
	.p2align	2, 0x0
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.19:
	.word	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.0
	.asciz	"s\000\000\000\305\002\000\000*\000\000"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.19, 16

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.20,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.20,"a",@progbits
	.p2align	2, 0x0
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.20:
	.word	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.0
	.asciz	"s\000\000\000\307\002\000\0002\000\000"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.20, 16

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.21,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.21,"a",@progbits
	.p2align	2, 0x0
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.21:
	.word	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.0
	.asciz	"s\000\000\000\325\002\000\000!\000\000"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.21, 16

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.22,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.22,"a",@progbits
	.p2align	2, 0x0
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.22:
	.word	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.0
	.asciz	"s\000\000\000\342\002\000\000C\000\000"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.22, 16

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.23,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.23,"a",@progbits
	.p2align	2, 0x0
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.23:
	.word	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.0
	.asciz	"s\000\000\000\343\002\000\000\023\000\000"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.23, 16

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.24,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.24,"a",@progbits
	.p2align	2, 0x0
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.24:
	.asciz	"\000\000\000\000\001\000\000\000\001\000\000"
	.word	_RNvXsR_NtCsjJ35ykBksse_12wanted_round22presentation_instancesNtB5_5ErrorNtNtCsl0oeNk2RCTH_4core3fmt5Debug3fmt
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.24, 16

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.25,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.25,"a",@progbits
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.25:
	.ascii	"known handle"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.25, 12

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.26,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.26,"a",@progbits
	.p2align	2, 0x0
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.26:
	.word	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.0
	.asciz	"s\000\000\000\342\002\000\000+\000\000"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.26, 16

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.27,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.27,"a",@progbits
	.p2align	2, 0x0
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.27:
	.word	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.0
	.asciz	"s\000\000\000\222\001\000\000\t\000\000"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.27, 16

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.28,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.28,"a",@progbits
	.p2align	2, 0x0
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.28:
	.word	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.0
	.asciz	"s\000\000\000+\001\000\000!\000\000"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.28, 16

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.29,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.29,"a",@progbits
	.p2align	2, 0x0
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.29:
	.word	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.0
	.asciz	"s\000\000\000<\001\000\000\t\000\000"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.29, 16

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.30,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.30,"a",@progbits
	.p2align	2, 0x0
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.30:
	.word	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.0
	.asciz	"s\000\000\000F\001\000\000\"\000\000"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.30, 16

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.31,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.31,"a",@progbits
	.p2align	2, 0x0
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.31:
	.word	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.0
	.asciz	"s\000\000\000\310\001\000\000-\000\000"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.31, 16

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.32,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.32,"a",@progbits
	.p2align	2, 0x0
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.32:
	.word	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.0
	.asciz	"s\000\000\000\367\001\000\000!\000\000"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.32, 16

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.33,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.33,"a",@progbits
	.p2align	2, 0x0
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.33:
	.word	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.0
	.asciz	"s\000\000\000\344\001\000\000-\000\000"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.33, 16

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.34,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.34,"a",@progbits
	.p2align	2, 0x0
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.34:
	.word	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.0
	.asciz	"s\000\000\000\345\001\000\000\t\000\000"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.34, 16

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.35,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.35,"a",@progbits
	.p2align	2, 0x0
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.35:
	.word	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.0
	.asciz	"s\000\000\000\326\001\000\000-\000\000"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.35, 16

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.36,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.36,"a",@progbits
	.p2align	2, 0x0
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.36:
	.word	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.0
	.asciz	"s\000\000\000\177\001\000\000*\000\000"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.36, 16

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.37,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.37,"a",@progbits
	.p2align	2, 0x0
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.37:
	.word	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.0
	.asciz	"s\000\000\000\032\001\000\000-\000\000"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.37, 16

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.38,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.38,"a",@progbits
	.p2align	2, 0x0
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.38:
	.word	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.0
	.asciz	"s\000\000\000\036\001\000\000\021\000\000"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.38, 16

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.39,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.39,"a",@progbits
	.p2align	2, 0x0
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.39:
	.word	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.0
	.asciz	"s\000\000\000\367\002\000\000!\000\000"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.39, 16

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.40,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.40,"a",@progbits
	.p2align	2, 0x0
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.40:
	.word	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.0
	.asciz	"s\000\000\000\002\003\000\000\020\000\000"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.40, 16

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.41,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.41,"a",@progbits
	.p2align	2, 0x0
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.41:
	.word	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.0
	.asciz	"s\000\000\000\205\001\000\000*\000\000"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.41, 16

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.42,@object
	.section	.rodata.cst8,"aM",@progbits,8
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.42:
	.ascii	"Capacity"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.42, 8

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.43,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.43,"a",@progbits
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.43:
	.ascii	"Input"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.43, 5

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.44,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.44,"a",@progbits
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.44:
	.ascii	"Stale"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.44, 5

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.45,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.45,"a",@progbits
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.45:
	.ascii	"State"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.45, 5

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.46,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.46,"a",@progbits
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.46:
	.ascii	"Duplicate"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.46, 9

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.47,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.47,"a",@progbits
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.47:
	.ascii	"Scope"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.47, 5

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.48,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.48,"a",@progbits
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.48:
	.ascii	"Referenced"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.48, 10

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.49,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.49,"a",@progbits
	.p2align	2, 0x0
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.49:
	.asciz	"\000\000\000\000\004\000\000\000\004\000\000"
	.word	_RNvXs1g_NtCsl0oeNk2RCTH_4core3fmtRNtNtCsjJ35ykBksse_12wanted_round7win_key5ErrorNtB6_5Debug3fmtCsegRPBNWAOX8_27wanted_instance_owner_check
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.49, 16

	.type	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.50,@object
	.section	.rodata..Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.50,"a",@progbits
.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.50:
	.ascii	"Key"
	.size	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.50, 3

	.type	.Lswitch.table._RNvXs1g_NtCsl0oeNk2RCTH_4core3fmtRNtNtCsjJ35ykBksse_12wanted_round7win_key5ErrorNtB6_5Debug3fmtCsegRPBNWAOX8_27wanted_instance_owner_check,@object
	.section	.rodata..Lswitch.table._RNvXs1g_NtCsl0oeNk2RCTH_4core3fmtRNtNtCsjJ35ykBksse_12wanted_round7win_key5ErrorNtB6_5Debug3fmtCsegRPBNWAOX8_27wanted_instance_owner_check,"a",@progbits
	.p2align	2, 0x0
.Lswitch.table._RNvXs1g_NtCsl0oeNk2RCTH_4core3fmtRNtNtCsjJ35ykBksse_12wanted_round7win_key5ErrorNtB6_5Debug3fmtCsegRPBNWAOX8_27wanted_instance_owner_check:
	.word	8
	.word	5
	.word	5
	.size	.Lswitch.table._RNvXs1g_NtCsl0oeNk2RCTH_4core3fmtRNtNtCsjJ35ykBksse_12wanted_round7win_key5ErrorNtB6_5Debug3fmtCsegRPBNWAOX8_27wanted_instance_owner_check, 12

	.type	.Lswitch.table._RNvXs1g_NtCsl0oeNk2RCTH_4core3fmtRNtNtCsjJ35ykBksse_12wanted_round7win_key5ErrorNtB6_5Debug3fmtCsegRPBNWAOX8_27wanted_instance_owner_check.56,@object
	.section	.rodata..Lswitch.table._RNvXs1g_NtCsl0oeNk2RCTH_4core3fmtRNtNtCsjJ35ykBksse_12wanted_round7win_key5ErrorNtB6_5Debug3fmtCsegRPBNWAOX8_27wanted_instance_owner_check.56,"a",@progbits
	.p2align	2, 0x0
.Lswitch.table._RNvXs1g_NtCsl0oeNk2RCTH_4core3fmtRNtNtCsjJ35ykBksse_12wanted_round7win_key5ErrorNtB6_5Debug3fmtCsegRPBNWAOX8_27wanted_instance_owner_check.56:
	.word	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.42
	.word	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.43
	.word	.Lanon.f4c91d6aee8ac242bbf1d9325eb7df7c.44
	.size	.Lswitch.table._RNvXs1g_NtCsl0oeNk2RCTH_4core3fmtRNtNtCsjJ35ykBksse_12wanted_round7win_key5ErrorNtB6_5Debug3fmtCsegRPBNWAOX8_27wanted_instance_owner_check.56, 12

	.ident	"rustc version 1.97.0-nightly (8ea53bcd7 2026-07-08) (1.97.0.0)"
	.section	".note.GNU-stack","",@progbits
