// To be able to reference these globals with the PTM docs,
// allow them to stay in their original case
#![allow(non_upper_case_globals)]

// ╔══════════════════════════════════════════════════════════╗
// ║  TPM Command Codes according to Library Part 2 Table 12  ║
// ║                                                          ║
// ║ Theoretically these have a specific format in the upper  ║
// ║ bits, but for spec-defined codes these are all 0,        ║
// ║ so these values match anyway (See "6.5.1 Format").       ║
// ╚══════════════════════════════════════════════════════════╝
pub const TPM_CC_FIRST: u32 = 0x0000011F;
pub const TPM_CC_NV_UndefineSpaceSpecial: u32 = 0x0000011F;
pub const TPM_CC_EvictControl: u32 = 0x00000120;
pub const TPM_CC_HierarchyControl: u32 = 0x00000121;
pub const TPM_CC_NV_UndefineSpace: u32 = 0x00000122;
pub const TPM_CC_ChangeEPS: u32 = 0x00000124;
pub const TPM_CC_ChangePPS: u32 = 0x00000125;
pub const TPM_CC_Clear: u32 = 0x00000126;
pub const TPM_CC_ClearControl: u32 = 0x00000127;
pub const TPM_CC_ClockSet: u32 = 0x00000128;
pub const TPM_CC_HierarchyChangeAuth: u32 = 0x00000129;
pub const TPM_CC_NV_DefineSpace: u32 = 0x0000012A;
pub const TPM_CC_PCR_Allocate: u32 = 0x0000012B;
pub const TPM_CC_PCR_SetAuthPolicy: u32 = 0x0000012C;
pub const TPM_CC_PP_Commands: u32 = 0x0000012D;
pub const TPM_CC_SetPrimaryPolicy: u32 = 0x0000012E;
pub const TPM_CC_FieldUpgradeStart: u32 = 0x0000012F;
pub const TPM_CC_ClockRateAdjust: u32 = 0x00000130;
pub const TPM_CC_CreatePrimary: u32 = 0x00000131;
pub const TPM_CC_NV_GlobalWriteLock: u32 = 0x00000132;
pub const TPM_CC_GetCommandAuditDigest: u32 = 0x00000133;
pub const TPM_CC_NV_Increment: u32 = 0x00000134;
pub const TPM_CC_NV_SetBits: u32 = 0x00000135;
pub const TPM_CC_NV_Extend: u32 = 0x00000136;
pub const TPM_CC_NV_Write: u32 = 0x00000137;
pub const TPM_CC_NV_WriteLock: u32 = 0x00000138;
pub const TPM_CC_DictionaryAttackLockReset: u32 = 0x00000139;
pub const TPM_CC_DictionaryAttackParameters: u32 = 0x0000013A;
pub const TPM_CC_NV_ChangeAuth: u32 = 0x0000013B;
pub const TPM_CC_PCR_Event: u32 = 0x0000013C;
pub const TPM_CC_PCR_Reset: u32 = 0x0000013D;
pub const TPM_CC_SequenceComplete: u32 = 0x0000013E;
pub const TPM_CC_SetAlgorithmSet: u32 = 0x0000013F;
pub const TPM_CC_SetCommandCodeAuditStatus: u32 = 0x00000140;
pub const TPM_CC_FieldUpgradeData: u32 = 0x00000141;
pub const TPM_CC_IncrementalSelfTest: u32 = 0x00000142;
pub const TPM_CC_SelfTest: u32 = 0x00000143;
pub const TPM_CC_Startup: u32 = 0x00000144;
pub const TPM_CC_Shutdown: u32 = 0x00000145;
pub const TPM_CC_StirRandom: u32 = 0x00000146;
pub const TPM_CC_ActivateCredential: u32 = 0x00000147;
pub const TPM_CC_Certify: u32 = 0x00000148;
pub const TPM_CC_PolicyNV: u32 = 0x00000149;
pub const TPM_CC_CertifyCreation: u32 = 0x0000014A;
pub const TPM_CC_Duplicate: u32 = 0x0000014B;
pub const TPM_CC_GetTime: u32 = 0x0000014C;
pub const TPM_CC_GetSessionAuditDigest: u32 = 0x0000014D;
pub const TPM_CC_NV_Read: u32 = 0x0000014E;
pub const TPM_CC_NV_ReadLock: u32 = 0x0000014F;
pub const TPM_CC_ObjectChangeAuth: u32 = 0x00000150;
pub const TPM_CC_PolicySecret: u32 = 0x00000151;
pub const TPM_CC_Rewrap: u32 = 0x00000152;
pub const TPM_CC_Create: u32 = 0x00000153;
pub const TPM_CC_ECDH_ZGen: u32 = 0x00000154;
pub const TPM_CC_HMAC: u32 = 0x00000155;
pub const TPM_CC_MAC: u32 = 0x00000155;
pub const TPM_CC_Import: u32 = 0x00000156;
pub const TPM_CC_Load: u32 = 0x00000157;
pub const TPM_CC_Quote: u32 = 0x00000158;
pub const TPM_CC_RSA_Decrypt: u32 = 0x00000159;
pub const TPM_CC_HMAC_Start: u32 = 0x0000015B;
pub const TPM_CC_MAC_Start: u32 = 0x0000015B;
pub const TPM_CC_SequenceUpdate: u32 = 0x0000015C;
pub const TPM_CC_Sign: u32 = 0x0000015D;
pub const TPM_CC_Unseal: u32 = 0x0000015E;
pub const TPM_CC_PolicySigned: u32 = 0x00000160;
pub const TPM_CC_ContextLoad: u32 = 0x00000161;
pub const TPM_CC_ContextSave: u32 = 0x00000162;
pub const TPM_CC_ECDH_KeyGen: u32 = 0x00000163;
pub const TPM_CC_EncryptDecrypt: u32 = 0x00000164;
pub const TPM_CC_FlushContext: u32 = 0x00000165;
pub const TPM_CC_LoadExternal: u32 = 0x00000167;
pub const TPM_CC_MakeCredential: u32 = 0x00000168;
pub const TPM_CC_NV_ReadPublic: u32 = 0x00000169;
pub const TPM_CC_PolicyAuthorize: u32 = 0x0000016A;
pub const TPM_CC_PolicyAuthValue: u32 = 0x0000016B;
pub const TPM_CC_PolicyCommandCode: u32 = 0x0000016C;
pub const TPM_CC_PolicyCounterTimer: u32 = 0x0000016D;
pub const TPM_CC_PolicyCpHash: u32 = 0x0000016E;
pub const TPM_CC_PolicyLocality: u32 = 0x0000016F;
pub const TPM_CC_PolicyNameHash: u32 = 0x00000170;
pub const TPM_CC_PolicyOR: u32 = 0x00000171;
pub const TPM_CC_PolicyTicket: u32 = 0x00000172;
pub const TPM_CC_ReadPublic: u32 = 0x00000173;
pub const TPM_CC_RSA_Encrypt: u32 = 0x00000174;
pub const TPM_CC_StartAuthSession: u32 = 0x00000176;
pub const TPM_CC_VerifySignature: u32 = 0x00000177;
pub const TPM_CC_ECC_Parameters: u32 = 0x00000178;
pub const TPM_CC_FirmwareRead: u32 = 0x00000179;
pub const TPM_CC_GetCapability: u32 = 0x0000017A;
pub const TPM_CC_GetRandom: u32 = 0x0000017B;
pub const TPM_CC_GetTestResult: u32 = 0x0000017C;
pub const TPM_CC_Hash: u32 = 0x0000017D;
pub const TPM_CC_PCR_Read: u32 = 0x0000017E;
pub const TPM_CC_PolicyPCR: u32 = 0x0000017F;
pub const TPM_CC_PolicyRestart: u32 = 0x00000180;
pub const TPM_CC_ReadClock: u32 = 0x00000181;
pub const TPM_CC_PCR_Extend: u32 = 0x00000182;
pub const TPM_CC_PCR_SetAuthValue: u32 = 0x00000183;
pub const TPM_CC_NV_Certify: u32 = 0x00000184;
pub const TPM_CC_EventSequenceComplete: u32 = 0x00000185;
pub const TPM_CC_HashSequenceStart: u32 = 0x00000186;
pub const TPM_CC_PolicyPhysicalPresence: u32 = 0x00000187;
pub const TPM_CC_PolicyDuplicationSelect: u32 = 0x00000188;
pub const TPM_CC_PolicyGetDigest: u32 = 0x00000189;
pub const TPM_CC_TestParms: u32 = 0x0000018A;
pub const TPM_CC_Commit: u32 = 0x0000018B;
pub const TPM_CC_PolicyPassword: u32 = 0x0000018C;
pub const TPM_CC_ZGen_2Phase: u32 = 0x0000018D;
pub const TPM_CC_EC_Ephemeral: u32 = 0x0000018E;
pub const TPM_CC_PolicyNvWritten: u32 = 0x0000018F;
pub const TPM_CC_PolicyTemplate: u32 = 0x00000190;
pub const TPM_CC_CreateLoaded: u32 = 0x00000191;
pub const TPM_CC_PolicyAuthorizeNV: u32 = 0x00000192;
pub const TPM_CC_EncryptDecrypt2: u32 = 0x00000193;
pub const TPM_CC_AC_GetCapability: u32 = 0x00000194;
pub const TPM_CC_AC_Send: u32 = 0x00000195;
pub const TPM_CC_Policy_AC_SendSelect: u32 = 0x00000196;
pub const TPM_CC_CertifyX509: u32 = 0x00000197;
pub const TPM_CC_ACT_SetTimeout: u32 = 0x00000198;
pub const TPM_CC_ECC_Encrypt: u32 = 0x00000199;
pub const TPM_CC_ECC_Decrypt: u32 = 0x0000019A;
pub const TPM_CC_PolicyCapability: u32 = 0x0000019B;
pub const TPM_CC_PolicyParameters: u32 = 0x0000019C;
pub const TPM_CC_NV_DefineSpace2: u32 = 0x0000019D;
pub const TPM_CC_NV_ReadPublic2: u32 = 0x0000019E;
pub const TPM_CC_SetCapability: u32 = 0x0000019F;
pub const TPM_CC_ReadOnlyControl: u32 = 0x000001A0;
pub const TPM_CC_PolicyTransportSPDM: u32 = 0x000001A1;
pub const TPM_CC_VerifySequenceComplete: u32 = 0x000001A3;
pub const TPM_CC_SignSequenceComplete: u32 = 0x000001A4;
pub const TPM_CC_VerifyDigestSignature: u32 = 0x000001A5;
pub const TPM_CC_SignDigest: u32 = 0x000001A6;
pub const TPM_CC_Encapsulate: u32 = 0x000001A7;
pub const TPM_CC_Decapsulate: u32 = 0x000001A8;
pub const TPM_CC_VerifySequenceStart: u32 = 0x000001A9;
pub const TPM_CC_SignSequenceStart: u32 = 0x000001AA;
pub const TPM_CC_LAST: u32 = 0x000001AA;
pub const CC_VEND: u32 = 0x20000000;

// ╔══════════════════════════════════════════════════════════╗
// ║  TPM_ST Constants according to Library Part 2 Table 21   ║
// ╚══════════════════════════════════════════════════════════╝

// Structure tags are used to disambiguate structures.
pub const TPM_ST_RSP_COMMAND: u16 = 0x00C4;
pub const TPM_ST_NULL: u16 = 0x8000;
pub const TPM_ST_NO_SESSIONS: u16 = 0x8001;
pub const TPM_ST_SESSIONS: u16 = 0x8002;
pub const TPM_ST_ATTEST_NV: u16 = 0x8014;
pub const TPM_ST_ATTEST_COMMAND_AUDIT: u16 = 0x8015;
pub const TPM_ST_ATTEST_SESSION_AUDIT: u16 = 0x8016;
pub const TPM_ST_ATTEST_CERTIFY: u16 = 0x8017;
pub const TPM_ST_ATTEST_QUOTE: u16 = 0x8018;
pub const TPM_ST_ATTEST_TIME: u16 = 0x8019;
pub const TPM_ST_ATTEST_CREATION: u16 = 0x801A;
pub const TPM_ST_ATTEST_NV_DIGEST: u16 = 0x801C;
pub const TPM_ST_CREATION: u16 = 0x8021;
pub const TPM_ST_VERIFIED: u16 = 0x8022;
pub const TPM_ST_AUTH_SECRET: u16 = 0x8023;
pub const TPM_ST_HASHCHECK: u16 = 0x8024;
pub const TPM_ST_AUTH_SIGNED: u16 = 0x8025;
pub const TPM_ST_MESSAGE_VERIFIED: u16 = 0x8024;
pub const TPM_ST_DIGEST_VERIFIED: u16 = 0x8027;
pub const TPM_ST_FU_MANIFEST: u16 = 0x8029;
