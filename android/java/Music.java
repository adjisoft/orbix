package com.orbix.game;

import android.content.res.AssetFileDescriptor;
import android.media.AudioAttributes;
import android.media.MediaPlayer;
import android.media.SoundPool;
import android.os.Handler;
import android.os.Looper;

/** Streams the looping tracks and fades between them. Runs on the main thread. */
final class Music implements Runnable {
    private static final String[] FILES = {"title", "cruise", "station", "combat"};
    private static final int STEP = 50, POLL = 5;
    private final MainActivity activity;
    private final Handler handler = new Handler(Looper.getMainLooper());
    private final MediaPlayer[] players = new MediaPlayer[FILES.length];
    private final float[] volume = new float[FILES.length];
    private int wanted = -1, ticks;
    private SoundPool pool;
    private int chime, alarm, heard;

    Music(MainActivity activity) { this.activity = activity; }

    void resume() {
        handler.removeCallbacks(this);
        if (pool == null) {
            pool = new SoundPool.Builder().setMaxStreams(2).setAudioAttributes(new AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_GAME).setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION).build()).build();
            chime = load("chime");
            alarm = load("alarm");
            heard = MainActivity.cue();
        }
        handler.post(this);
    }

    void pause() {
        handler.removeCallbacks(this);
        for (MediaPlayer p : players) if (p != null && p.isPlaying()) p.pause();
    }

    void release() {
        handler.removeCallbacks(this);
        if (pool != null) { pool.release(); pool = null; }
        for (int i = 0; i < players.length; i++) if (players[i] != null) { players[i].release(); players[i] = null; }
    }

    @Override
    public void run() {
        if (ticks++ % POLL == 0) {
            wanted = MainActivity.track();
            int c = MainActivity.cue();
            // Without music there is no sound at all
            if (c != heard && wanted >= 0 && pool != null) pool.play((c & 3) == 2 ? alarm : chime, 0.7f, 0.7f, 1, 0, 1f);
            heard = c;
        }
        for (int i = 0; i < players.length; i++) {
            boolean on = i == wanted;
            if (on && players[i] == null) players[i] = open(i);
            MediaPlayer p = players[i];
            if (p == null) continue;
            // Combat comes in fast; everything else drifts
            float speed = on ? (i == 3 ? 0.05f : 0.02f) : 0.02f;
            volume[i] = on ? Math.min(0.8f, volume[i] + speed) : Math.max(0f, volume[i] - speed);
            if (volume[i] > 0f && !p.isPlaying()) p.start();
            p.setVolume(volume[i], volume[i]);
            if (volume[i] == 0f && !on) { p.release(); players[i] = null; }
        }
        handler.postDelayed(this, STEP);
    }

    private int load(String name) {
        try (AssetFileDescriptor f = activity.getAssets().openFd("music/" + name + ".ogg")) {
            return pool.load(f, 1);
        } catch (Exception e) {
            android.util.Log.w("orbix", "sound " + name, e);
            return 0;
        }
    }

    private MediaPlayer open(int i) {
        MediaPlayer p = new MediaPlayer();
        try (AssetFileDescriptor f = activity.getAssets().openFd("music/" + FILES[i] + ".ogg")) {
            p.setAudioAttributes(new AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_GAME).setContentType(AudioAttributes.CONTENT_TYPE_MUSIC).build());
            p.setDataSource(f.getFileDescriptor(), f.getStartOffset(), f.getLength());
            p.setLooping(true);
            p.prepare();
            return p;
        } catch (Exception e) {
            android.util.Log.w("orbix", "music " + FILES[i], e);
            p.release();
            wanted = -1;
            return null;
        }
    }
}
