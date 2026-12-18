"""Generate two short, quiet PCM cues. Only needed to regenerate assets."""
import math
import struct
import wave
for name, hz, seconds in [('ring', 740, 0.09), ('miss', 185, 0.14)]:
    with wave.open('assets/audio/'+name+'.wav','wb') as out:
        out.setparams((1,2,44100,0,'NONE','not compressed'))
        for i in range(int(44100*seconds)):
            t=i/44100
            envelope=min(1,t/0.006)*(1-t/seconds)**2
            out.writeframesraw(struct.pack('<h',int(5400*envelope*math.sin(2*math.pi*hz*t))))
