---------------------------- MODULE HidePointer ----------------------------
(*
  Hide-pointer restore for CatCursor.

  Every action is one indivisible step in the real code:

    SetHidePointer  src/model.rs Model::set_hidePointer
    Start           src/overlay.rs Overlay::start
    Stop            src/overlay.rs Overlay::stop  (calls SystemPointer::show)
    Frame           src/overlay.rs Overlay::frame hide block
    ScanCovered     src/overlay.rs Overlay::slowPoll scan result -> pointerCovered
    SetScript       src/overlay.rs Overlay::frame reads script.is_none()
    Hide            src/overlay.rs SystemPointer::hide
    Show            src/overlay.rs SystemPointer::show
    ExternalShow    another process makes CGCursorIsVisible true
    Crash           src/safety.rs restore_signal -> SystemPointer::restoreOnCrash
    Launch          src/app.rs applicationDidFinishLaunching
                    SystemPointer::recoverIfLeftHidden then armCrashFlag
    Quit            src/app.rs applicationWillTerminate -> Overlay::stop

  hideCount is the CGDisplayHideCursor count for one display.
  hidden is SystemPointer's HIDDEN counter.
  flag is NSUserDefaults catCursorPointerHidden (FLAG_KEY).
  crashFlag is the pointer.crash byte.
*)
EXTENDS Integers, TLC

CONSTANTS MaxHidden, MaxHideCount, RecoverShows

VARIABLES
    alive,
    running,
    hidePointer,
    script,
    pointerCovered,
    wantPointerHidden,
    hidden,
    hideCount,
    flag,
    crashFlag,
    tick

vars ==
    <<alive, running, hidePointer, script, pointerCovered, wantPointerHidden,
      hidden, hideCount, flag, crashFlag, tick>>

Visible == hideCount = 0

ShouldHide == hidePointer /\ ~script /\ ~pointerCovered

HideVars == <<hidden, hideCount, flag, crashFlag>>

Init ==
    /\ alive = TRUE
    /\ running = FALSE
    /\ hidePointer \in BOOLEAN
    /\ script = FALSE
    /\ pointerCovered = FALSE
    /\ wantPointerHidden = FALSE
    /\ hidden = 0
    /\ hideCount = 0
    /\ flag = FALSE
    /\ crashFlag = FALSE
    /\ tick = 0

(* SystemPointer::hide. Assumes enable_background_cursor succeeded and
   hide_all succeeded, so a successful hide leaves hideCount at least 1. *)
Hide ==
    /\ hidden < MaxHidden
    /\ hideCount < MaxHideCount
    /\ IF hidden = 0 THEN
           /\ hidden' = 1
           /\ hideCount' = hideCount + 1
           /\ flag' = TRUE
           /\ crashFlag' = TRUE
       ELSE IF Visible THEN
           /\ hidden' = hidden + 1
           /\ hideCount' = hideCount + 1
           /\ UNCHANGED <<flag, crashFlag>>
       ELSE
           UNCHANGED HideVars

(* SystemPointer::show. Loops while HIDDEN > 0, then clears both flags.
   If HIDDEN is already 0 it does not call CGDisplayShowCursor. *)
Show ==
    /\ hidden' = 0
    /\ hideCount' = IF hideCount > hidden THEN hideCount - hidden ELSE 0
    /\ flag' = FALSE
    /\ crashFlag' = FALSE

SetHidePointerOn ==
    /\ alive
    /\ hidePointer' = TRUE
    /\ UNCHANGED <<alive, running, script, pointerCovered, wantPointerHidden,
                   hidden, hideCount, flag, crashFlag, tick>>

SetHidePointerOff ==
    /\ alive
    /\ hidePointer' = FALSE
    /\ UNCHANGED <<alive, running, script, pointerCovered, wantPointerHidden,
                   hidden, hideCount, flag, crashFlag, tick>>

Start ==
    /\ alive
    /\ ~running
    /\ running' = TRUE
    /\ UNCHANGED <<alive, hidePointer, script, pointerCovered, wantPointerHidden,
                   hidden, hideCount, flag, crashFlag, tick>>

Stop ==
    /\ alive
    /\ running
    /\ running' = FALSE
    /\ wantPointerHidden' = FALSE
    /\ pointerCovered' = FALSE
    /\ Show
    /\ UNCHANGED <<alive, hidePointer, script, tick>>

FrameHide ==
    /\ wantPointerHidden' = TRUE
    /\ Hide

FrameShow ==
    /\ wantPointerHidden' = FALSE
    /\ Show

FrameKeep ==
    /\ UNCHANGED wantPointerHidden
    /\ IF ShouldHide /\ tick' = 0 THEN Hide ELSE UNCHANGED HideVars

Frame ==
    /\ alive
    /\ running
    /\ tick' = (tick + 1) % 6
    /\ IF ShouldHide # wantPointerHidden THEN
           IF ShouldHide THEN FrameHide ELSE FrameShow
       ELSE
           FrameKeep
    /\ UNCHANGED <<alive, running, hidePointer, script, pointerCovered>>

ScanCovered ==
    /\ alive
    /\ running
    /\ pointerCovered' = ~pointerCovered
    /\ UNCHANGED <<alive, running, hidePointer, script, wantPointerHidden,
                   hidden, hideCount, flag, crashFlag, tick>>

SetScript ==
    /\ alive
    /\ script' = ~script
    /\ UNCHANGED <<alive, running, hidePointer, pointerCovered, wantPointerHidden,
                   hidden, hideCount, flag, crashFlag, tick>>

ExternalShow ==
    /\ hideCount > 0
    /\ hideCount' = 0
    /\ UNCHANGED <<alive, running, hidePointer, script, pointerCovered,
                   wantPointerHidden, hidden, flag, crashFlag, tick>>

(* restoreOnCrash writes the crash byte whenever the flag file is armed.
   armCrashFlag runs at launch, so every crash writes crashFlag. *)
Crash ==
    /\ alive
    /\ alive' = FALSE
    /\ running' = FALSE
    /\ hidden' = 0
    /\ wantPointerHidden' = FALSE
    /\ pointerCovered' = FALSE
    /\ crashFlag' = TRUE
    /\ UNCHANGED <<hidePointer, script, hideCount, flag, tick>>

LaunchRecover ==
    /\ hideCount' = IF hideCount > RecoverShows THEN hideCount - RecoverShows ELSE 0
    /\ flag' = FALSE
    /\ crashFlag' = FALSE

LaunchKeep ==
    UNCHANGED <<hideCount, flag, crashFlag>>

Launch ==
    /\ ~alive
    /\ alive' = TRUE
    /\ running' = FALSE
    /\ hidden' = 0
    /\ wantPointerHidden' = FALSE
    /\ pointerCovered' = FALSE
    /\ script' = FALSE
    /\ tick' = 0
    /\ IF flag \/ crashFlag THEN LaunchRecover ELSE LaunchKeep
    /\ UNCHANGED hidePointer

QuitStop ==
    /\ running' = FALSE
    /\ wantPointerHidden' = FALSE
    /\ pointerCovered' = FALSE
    /\ Show

QuitIdle ==
    /\ ~running
    /\ UNCHANGED <<running, wantPointerHidden, pointerCovered, hidden, hideCount,
                   flag, crashFlag>>

Quit ==
    /\ alive
    /\ alive' = FALSE
    /\ hidden' = 0
    /\ IF running THEN QuitStop ELSE QuitIdle
    /\ UNCHANGED <<hidePointer, script, tick>>

Next ==
    \/ SetHidePointerOn
    \/ SetHidePointerOff
    \/ Start
    \/ Stop
    \/ Frame
    \/ ScanCovered
    \/ SetScript
    \/ ExternalShow
    \/ Crash
    \/ Launch
    \/ Quit

Spec == Init /\ [][Next]_vars

(* Overlay is stopped: Overlay::stop must have put the pointer back. *)
IdleCursorVisible ==
    alive /\ ~running => Visible

(* frame saw shouldHide false: SystemPointer::show must have run. *)
WantOffCursorVisible ==
    alive /\ running /\ ~wantPointerHidden => Visible

(* A live hide must leave a recover flag for the next launch. *)
HiddenImpliesFlag ==
    alive /\ hidden > 0 => flag /\ crashFlag

(* A dead process that left the cursor hidden must leave a recover flag. *)
CrashRecoverable ==
    ~alive /\ hideCount > 0 => (flag \/ crashFlag)

HideCountBound ==
    /\ hidden <= MaxHidden
    /\ hideCount <= MaxHideCount

=============================================================================
