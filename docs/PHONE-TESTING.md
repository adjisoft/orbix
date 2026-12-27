# Testing on phones

1. Install the APK from [Releases](https://github.com/adjisoft/orbix/releases). Android will ask for permission to install from that source.
2. Charge the battery above 30%, switch off power saving and close other apps.
3. Open Orbix, tap **Phone test** and leave the screen alone for about 35 seconds.
4. Tap **Share report** and send the text.
5. Play for ten minutes: walk through a station, undock, travel to another planet, dock, fight, jump to another system.
6. Listen to the music: it should change smoothly when docking and when pirates come, and stop when the app is closed or the screen is locked.
7. Try the physics: switch off **Assist** (on the watch or computer) near a planet, fly with your own thrust and read the lowest and highest point of the orbit. Tap the small disc at the top right for the orbit figures, and **Time** to speed up time.
8. On the galaxy map, find Gaia BH1 (tides tear the ship apart) and Sagittarius A* (the ship can get close in one piece). Is the bending of the light smooth?
9. Land on the Moon or Mars: get close, tap **Land**, then walk, drive and scan. Is the surface smooth, and not too dark?
10. Open **Hail** near a station or a ship. The portrait may appear a moment later, but the game must not stutter.
11. In a station: hire crew, take a mission, change a module and look at the shipyard.
12. Walk inside a station, on a carrier (Early Signal, starts at Sol) and in your own ship. Is the stick comfortable, are people and text large enough, and is changing rooms smooth?
13. Open the watch, the phone, the tablet and the computer: are their buttons large enough for a thumb?
14. Open the system map and the galaxy map, then pinch to zoom.

New in 0.5:

15. Undock, **Travel**, choose Mars, then **Wait**. Does it take the right time, and can you hear the arrival sound?
16. During an incident, try every choice. Tap a damaged room and send the crew. Are rooms and text large enough on the phone, above all in large ships?
17. Let pirates board the ship and fight them. Is the **Attack** button comfortable?
18. Land in New York or Shenzhen, go out with **Outside**, then drive to another region from the **World** map.
19. Buy a Beam saber and a vehicle in the **Armoury**.
20. Does the frame rate drop in towns or on a titan?

New in 0.6:

21. Dock at three different stations (for example Gagarin Station, Galilei Port and Venera Outpost) and open **Rooms**, then **Whole station**. Are the shapes different, and is the plan readable?
22. Pick a garden or a cafe far away and tap **Walk there**. Is the tram ride smooth? Does the frame rate drop on arrival?
23. Stand next to somebody and tap **Talk**. Is the card readable, and do the speech bubbles have the right size?
24. Wait in a concourse for a minute or two. Do people sit down, chat and walk around you? Help somebody with an orange "!".
25. Go outside in New York and other cities. Does the pilot stop at the walls of round and angled buildings?

New in 0.7:

26. Drive a rover on Titan, Mars and Earth for a few minutes. Does anything stop it that cannot be seen? Can you still walk through somebody or something?
27. Walk around your parked ship, at its wings and engines, in a hangar and outside.
28. Fly towards a planet and away from it, by hand and in **Free flight**. Does it grow and shrink naturally, without hiding the ship?
29. Watch each device start up. Play every game once; are swipes and taps recognised?
30. Ask three people for their address, write to them, call them, and look at the inbox later.
31. Stand in somebody's way on the pavement and in the road.
32. Walk and drive through Tokyo, London and Jakarta. **What is the frame rate** there, compared with a station?
33. Enter some buildings and use the lift. Look for a factory, a refinery and a farm.
34. Stand still at the Plaza, the Farm and the Factory of Gagarin Station for two minutes. Does everybody get past each other? **What is the frame rate** now (34 to 40 FPS at the Plaza in 0.7.0)?

Saved games from 0.2.0 still load, but the pilot starts again at Earth and the old ship is paid out in credits.

Also watch for: buttons hidden by the camera hole, two thumbs at once (steering and firing), a hot phone, and the game after switching to another app and back.

## Automatic quality

| RAM | Quality | Height of the world picture | Planet pictures | Particles |
|---|---|---|---|---|
| 3 GB | Low | 540 | 256 | 160 |
| 4 to 6 GB | Medium | 720 | 256 | 400 |
| 8 GB and up | High | up to 1440 | 512 | 900 |

The HUD is always as sharp as the screen. When the frame rate stays below 45 for four seconds, automatic quality goes down one step. This happens only with the setting Auto, and not during the test.

## Targets

The Battle stage (40 ships) should reach at least 28 FPS on the slow frames, with the app below 200 MB of memory. These are targets, **not measurements**. On a server, one scene takes 185 to 275 MB at Low quality, including the software renderer, so the memory target may be missed. Memory figures from phones are needed most, above all with 3 GB.

## Results

| Phone | RAM | Quality | Calm | Battle | Stress | Memory | Notes |
|---|---|---|---|---|---|---|---|
| not named (0.3.0) | ? | ? | | | | | Screenshot 1600x720: 59 FPS in flight near Pluto. Complaints: planets block the view, crowded HUD. Changed in 0.4.0 |
| not named (0.6.0) | ? | ? | | | | | Screenshots and a video, 1600x720. Complaints: a rover stops at nothing, people and things can be walked through, ruts through buildings, empty worlds. Changed in 0.7.0 |
| not named (0.7.0) | ? | ? | | | | | Three videos, 1600x720, Gagarin Station: 34 to 40 FPS at the Plaza and the Factory, 52 to 60 FPS at the Farm. Complaint: people crowd together at one point, circle each other and never get on. Changed in 0.7.1 |
| | 3 GB | | | | | | |
| | 4 GB | | | | | | |
| | 12 GB | | | | | | |
