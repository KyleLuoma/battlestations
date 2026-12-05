# A command line / TUI for live music performance

## Context
I (the owner) am a computer scientist researcher who is a member of a small amateur band that does 70s-2000s alternative and pop covers for small low-stress venues. I alternate between playing guitar (mostly backup / rhythm, but sometimes lead) and keys (piano, organ, synth). I don't have time to devote to memorizing everything about every song (chords, transitions, patch numbers, effects on guitar, etc.) and need a program that I can run live that does this for me.

## Overarching design requirements

- I want this to be reliable and memory safe, so write it in Rust.
- This will initially be deployed on a raspberry pi 4 with an elk pi audio hat, so target the arm architecture with flexibility to compile on x86/x64 in the future.
- It will be on a smaller 4:3 aspect ration screen with some of the edges blocked out, so being able to adjust visible area in the UI is critical.
- Modularity and configurability is critical - I want to be able to add features organically (i.e., myself, without AI, in the future). Configurations should be able to be made both in a UI and also with intuitive config files (e.g., yaml, json, etc.).
- Make use of the elk audio OS (https://www.elk.audio/architecture), do not re-build features that are already available here.
- Make use of vst style plugins where it makes sense. Don't re-invent things like the midi protocol, audio processing, etc. when we can simply use what already exists.
- midi 1 compatibility with a path to midi 2 compatibility in future releases

## Specific features
I want the program to have these following features.

- Flexible TUI that changes content based on what's important. For example, if I'm playing rhythm guitar only for a song, then I should see the chords, and my effects pedal should receive a progrm change through USB. If I'm playing keyboard, then I would want to see chords, specific annotation for some parts where there are more complex melodies, and program countrol / patch changes should be transmitted.

- Song cards for each song in a set. Song cards should be standardized with specific sections for things like lyrics, chords, guitar effects, synth patches, samples.

- A song card editor, with an AI-powered feature that can help auto-generate a song card given various artifacts (e.g., tabs, chords, lyrics, maybe even an audio or video file).

- A song card view manager that allows me to select what information I want to see live.

- A live performance mode that allows easy transition between songs using either keyboard, mouse, or midi controller input to move between songs, and scroll through multiple pages for an individual song.

- Idea, need to think about this, but let's consider some design options for auto scrolling live songs based on time, midi note input, or maybe even audio analysis. Could be cool, but a lower priority stretch goal after MVP.

- Interface with vst-style plugins on the same device that is running the performance manager. The elk pi hat has audio and midi in/out. The midi out should be used to transmit control changes to my devices (listed below). The midi in would receive both notes and controller outputs from my midi controller. THe audio in / out should be able to be routed as an effect processor which can be swapped out based on which song is selected, or a generator (synth or sampler plugin) also swappable based on which song card is selected.

- Live assistance audio output (e.g., click track, text-to-speech)

- Other features that I missed that you think are necessary or complementary to what I've listed here.

## My gear
Here is what I'm using currently. This program should be modular, so don't hard code my specific gear into the code, but instead make config files that can represent this (and other gear that I buy later).

Keyboard: Roland RD-700
Guitar: Fender stratocaster
Guitar multi-effects pedal: Digitech RP-360X (Uses USB for receiving control changes) (Note on this: I think it would be a cool side quest to figure out how to interact with this pedal via USB without using the native PC app. Write up some ideas on this in a plan but don't implement this specifically in this project. Leave a space for it in the design.)
Synth: Kork Microkorg S
Synth: FM-1 with Baudgirl firmware
Midi controller: Novation FL Key 2

## Set list example:
COCKTAIL HOUR		
1	opener	The Cure - Just Like Heaven (Alt. Friday I'm in Love)
2		Sublime - Santeria
3		Weezer - Island in the Sun
4	kristen break	Tom Petty - Won't Back Down
5		Counting Crows - Hanginaround
6		REM - Losing my Religion
7		Taylor Swift - All Too Well
8	kristen break	Beatles - Back in the USSR
9		Nine Days - Story of a Girl
10		Coldplay - Yellow (Alt. Fix You)
11		Credence Clearwater Revival - Bad Moon Rising
12	closer	Rayland Baxter - Yellow Eyes (stretch goal!)
		
DANCE HOUR		
1	opener	The Romantics - What I Like About You
2		Bleachers - Rollercoaster
3		Smash Mouth / The Monkees - I'm a Believer
4	break	Led Zeppelin - Rock and Roll
5		Bonnie Tyler - Holding Out for a Hero
6		Chuck Berry - Johnny B Goode
7		Cars - All I Need Is You
8	break	ACDC - Shook me all night long
9		Huey Lewis and the News - The Power of Love
10		Tom Cochrane - Life is a Highway
11	closer	Semisonic - Closing Time