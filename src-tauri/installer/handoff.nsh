; The language picked in the setup's language window reaches the app once
; (ProAnima Brand inst-handoff, standard.handoff): $INSTDIR\setup-choice.json,
;
;   {"language":"<the brand's code>","written_at":<Unix seconds>}
;
; written only when the person picked another language than the one the window
; opened with. NSIS opens it in the system's UI language: the same language,
; else the same primary language, else the first of tauri.conf.json's list,
; English. The window shows only when no earlier setup remembered a language
; (HKCU "Installer Language", which Modern UI writes after the files are in
; place, so the setup still sees the value from before). An update, a passive or
; silent setup, or one with a remembered language shows no window: no choice, no
; file. Every setup removes an older file first, and so does the uninstaller.
; The app applies a written_at it has not applied yet (src/lib/language.ts,
; applySetupChoice; src-tauri reads the file beside the program).
;
; tests/installer.test.mjs holds the languages here to tauri.conf.json's.

!define SIGNALLAB_HANDOFF_FILE "setup-choice.json"

; ${ID} a language of the setup → ${OUT} the brand's code ("" for another).
!macro SIGNALLAB_HANDOFF_CODE ID OUT
  StrCpy ${OUT} ""
  ${Switch} ${ID}
    ${Case} ${LANG_ENGLISH}
      StrCpy ${OUT} "en"
      ${Break}
    ${Case} ${LANG_RUSSIAN}
      StrCpy ${OUT} "ru"
      ${Break}
    ${Case} ${LANG_SPANISH}
      StrCpy ${OUT} "es"
      ${Break}
    ${Case} ${LANG_FRENCH}
      StrCpy ${OUT} "fr"
      ${Break}
    ${Case} ${LANG_GERMAN}
      StrCpy ${OUT} "de"
      ${Break}
    ${Case} ${LANG_PORTUGUESEBR}
      StrCpy ${OUT} "pt-BR"
      ${Break}
    ${Case} ${LANG_SIMPCHINESE}
      StrCpy ${OUT} "zh-Hans"
      ${Break}
    ${Case} ${LANG_JAPANESE}
      StrCpy ${OUT} "ja"
      ${Break}
    ${Case} ${LANG_KOREAN}
      StrCpy ${OUT} "ko"
      ${Break}
    ${Case} ${LANG_HINDI}
      StrCpy ${OUT} "hi"
      ${Break}
    ${Case} ${LANG_ARABIC}
      StrCpy ${OUT} "ar"
      ${Break}
  ${EndSwitch}
!macroend

; One language of the setup against the system's UI language ($R2): $R3 holds the
; same language, $R4 the same primary language (the low ten bits of a LANGID).
!macro SIGNALLAB_HANDOFF_MATCH ID
  ${If} $R2 = ${ID}
    StrCpy $R3 ${ID}
  ${EndIf}
  IntOp $R5 $R2 & 0x3FF
  IntOp $R6 ${ID} & 0x3FF
  ${If} $R5 = $R6
    StrCpy $R4 ${ID}
  ${EndIf}
!macroend

; Writes the file when ${LANGID}, the language the setup runs in, is not the one
; its window opened with. Uses no state of the setup: the hook below decides
; whether the window was shown at all.
!macro SIGNALLAB_HANDOFF_DECIDE LANGID
  Push $R1
  Push $R2
  Push $R3
  Push $R4
  Push $R5
  Push $R6
  System::Call 'kernel32::GetUserDefaultUILanguage() i .R2'
  StrCpy $R3 ""
  StrCpy $R4 ""
  !insertmacro SIGNALLAB_HANDOFF_MATCH ${LANG_ENGLISH}
  !insertmacro SIGNALLAB_HANDOFF_MATCH ${LANG_RUSSIAN}
  !insertmacro SIGNALLAB_HANDOFF_MATCH ${LANG_SPANISH}
  !insertmacro SIGNALLAB_HANDOFF_MATCH ${LANG_FRENCH}
  !insertmacro SIGNALLAB_HANDOFF_MATCH ${LANG_GERMAN}
  !insertmacro SIGNALLAB_HANDOFF_MATCH ${LANG_PORTUGUESEBR}
  !insertmacro SIGNALLAB_HANDOFF_MATCH ${LANG_SIMPCHINESE}
  !insertmacro SIGNALLAB_HANDOFF_MATCH ${LANG_JAPANESE}
  !insertmacro SIGNALLAB_HANDOFF_MATCH ${LANG_KOREAN}
  !insertmacro SIGNALLAB_HANDOFF_MATCH ${LANG_HINDI}
  !insertmacro SIGNALLAB_HANDOFF_MATCH ${LANG_ARABIC}
  ; The language the window opened with: the same, else the same primary, else English.
  ${If} $R3 == ""
    StrCpy $R3 $R4
  ${EndIf}
  ${If} $R3 == ""
    StrCpy $R3 ${LANG_ENGLISH}
  ${EndIf}
  ${If} ${LANGID} <> $R3
    !insertmacro SIGNALLAB_HANDOFF_CODE ${LANGID} $R1
    ${If} $R1 != ""
      ; Unix seconds from the system's FILETIME (100 ns since 1601).
      System::Call 'kernel32::GetSystemTimeAsFileTime(*l .R2)'
      System::Int64Op $R2 - 116444736000000000
      Pop $R2
      System::Int64Op $R2 / 10000000
      Pop $R2
      ClearErrors
      FileOpen $R4 "$INSTDIR\${SIGNALLAB_HANDOFF_FILE}" w
      ${IfNot} ${Errors}
        FileWrite $R4 '{"language":"$R1","written_at":$R2}$\n'
        FileClose $R4
      ${EndIf}
    ${EndIf}
  ${EndIf}
  Pop $R6
  Pop $R5
  Pop $R4
  Pop $R3
  Pop $R2
  Pop $R1
!macroend

; In the setup, after the files: an older choice goes; a new one is written only
; when the language window was shown, that is, by an interactive setup that is
; not an update and found no remembered language.
!macro SIGNALLAB_HANDOFF
  Delete "$INSTDIR\${SIGNALLAB_HANDOFF_FILE}"
  ${IfNot} ${Silent}
  ${AndIf} $PassiveMode <> 1
  ${AndIf} $UpdateMode <> 1
    Push $R0
    ReadRegStr $R0 HKCU "${MANUPRODUCTKEY}" "Installer Language"
    ${If} $R0 == ""
      !insertmacro SIGNALLAB_HANDOFF_DECIDE $LANGUAGE
    ${EndIf}
    Pop $R0
  ${EndIf}
!macroend
