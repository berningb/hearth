# Sound and music

<!-- chains start -->
**Follow the simulation**

- [[RW 95 - Raids, endings, audio and randomness#95.07|95.07 · Why can a valid one-shot sound be skipped a second time?]]
- [[RW 95 - Raids, endings, audio and randomness#95.08|95.08 · How does a sound variant become part of the recent-play history?]]
- [[RW 95 - Raids, endings, audio and randomness#95.09|95.09 · Can a looping sound start if the object making it has disappeared?]]
<!-- chains end -->

[[RimWorld field guide]] · [[RimWorld open questions]]

[[RimWorld chapter - atlas|Related chapter]] · 4 of 5 resolved

## 37.01

- [x] **Trace audio triggers, variants and repeated events**

Subsound playback requires a resolved grain, valid sound context, permitted speed and sample capacity. The random grain routine considers recent choices when multiple grains are available.

NeverLastHalf samples again if the chosen grain matches its recent list. A one-grain subsound exits the loop immediately. A failed SampleOneShot creation returns before recording the grain as played or notifying the slot. Playback can count as a slot admission independent of whether a different sample with the same tag is already sounding. If the sample is admitted, recording the successful grain updates the recent selections. If the one-shot factory returns null, neither its slot length nor its grain history updates.

**Sources**  
Verse.Sound.SubSoundDef.TryPlay / RandomizedResolvedGrain  
SubSoundDef.RandomizedResolvedGrain / TryPlay / Notify_GrainPlayed / SubSoundDef.TryPlay / SampleOneShotManager.TryAddPlayingOneShot

**Resolved** · Traced

## 37.02

- [ ] **Measure distance, camera zoom, muffling and simultaneous voices**

One-shot playback supports configurable oldest, newest or nearest-style priority. Nearest scoring uses inverse squared camera distance, and same-def starts are capped within 0.05 real seconds or the same frame.

A same-def sample aged 0.04 seconds still counts for admission, as does an older sample with the current start frame. A sample at exactly 0.05 seconds on an earlier frame stops counting for this early admission check. Nearest priority is 1 divided by one plus the horizontal squared distance. Newest is 1 divided by one plus real-time age. Existing uses age as the score. At maxVoices the manager stops the least-important existing matching subsound or nonempty shared tag before adding the newcomer. Positional sounds use spatial blend 1 and min/max distance, while camera sounds use blend 0. Full vacuum in a vacuum biome multiplies a dampened positional sound's volume by 0.05 and sets a 400 Hz cutoff.

**Sources**  
Verse.Sound.SampleOneShotManager.CanAddPlayingOneShot and priority calculation  
SampleOneShotManager.CanAddPlayingOneShot / TryAddPlayingOneShot / SampleOneShotManager.ImportanceOf / LeastImportantOf / SampleOneShot.TryMakeAndPlay / SubSoundDef.IsSameOrHasSameTag

**Still open**  
Need actual mixing and perceived attenuation measurements.

## 37.03

- [x] **Follow ambient layers under time, biome and weather changes**

Weather ambience uses sustained sounds. Weather changes manage the sustainers, while the update loop adjusts their volumes and retires ones that should no longer play.

The transition owner can maintain multiple sustainers while updating volume. A weather definition abandoning a sustainer leaves its voice to the cleanup path. This differs from scheduling a new short sound each tick. Weather sustainer volume adds the previous weather's share of 1 minus the transition fraction and the new weather's share of the fraction if they use that same sound. With the same entry in both, the total remains 1. A different current map or a window that silences ambient sound makes it zero. At 0.0001 or lower the sustainer ends. Switching maps schedules a rebuild of the biome sustainers. Existing biome loops end and the new biome’s ambient definitions start on the camera. Altitude wind is separately suppressed by noAmbientWind. The time parameter uses the current map’s fractional local hour. Jungle insect day volume rises from approximately zero at hour 1.74 to one at 3.74 and falls from one at 19.08 to zero at 22.04. The night curve reverses that pattern. These are control values before the other volume factors.

**Sources**  
WeatherManager.TransitionTo / AmbientSoundsTick / SetAmbienceSustainersVolume  
WeatherManager.TransitionTo / AmbientSoundsTick / SetAmbienceSustainersVolume / VolumeOfAmbientSound / SetAmbienceSustainersVolume, AmbientSoundManager.RecreateMapSustainers, SoundParamSource_TimeOfDay.ValueFor, World_Sustainers_Ambiences.xml

**Resolved** · Traced

## 37.04

- [x] **Check combat music, transitions, silence and speed changes**

The play music manager maintains a danger mode, song position and transition fades. Sequences can define their own paused-volume factor.

A sequence can supply its own pause volume factor. Switching danger changes sequence selection criteria and uses the transition path rather than resetting every track whenever a pawn enters combat. A normal unforced song fades over 10 seconds if its tense flag disagrees with danger mode. When danger starts during a silence longer than the tension maximum, the next start can move to 2–5 seconds away. Default relaxed silence is 85–105 seconds. Pause fades the factor over 0.5 seconds, and the music clock reads Unity real playback time rather than game tick count.

**Sources**  
MusicManagerPlay.DangerMusicMode / MusicUpdate / PausedVolumeFactor  
MusicManagerPlay.DangerMusicMode / MusicUpdate / PausedVolumeFactor / MusicManagerPlay.MusicUpdate / CurTime

**Resolved** · Traced

## 37.05

- [x] **Trace UI sounds and warning priority**

Message definitions can specify a sound. Letters play their sound on the camera, and one-shot manager admission checks can limit repeated samples.

A duplicate message on a later frame can replay its sound even though the list gains no row. A letter's camera one-shot still reaches admission, so a posted warning can outnumber admitted audio voices. ThreatBig and ThreatSmall use distinct urgent arrival sounds. PositiveEvent uses LetterArrive_Good and NeutralEvent uses LetterArrive. Both letter arrival and message sounds invoke the camera one-shot path, then sound definitions supply the voice policy. The severity flag participates directly in the pause threshold and does not bypass the sound manager.

**Sources**  
Verse.Messages.Message, Verse.LetterStack.ReceiveLetter and Verse.Sound.SampleOneShotManager.CanAddPlayingOneShot  
Messages.AcceptsMessage / LetterStack.ReceiveLetter / SampleOneShotManager.CanAddPlayingOneShot / Core/Defs/Misc/LetterDefs/StandardLetters.xml / Messages.Message / SoundStarter.PlayOneShotOnCamera

**Resolved** · Traced

