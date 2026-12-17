#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic)."""
import math, os
from PIL import Image, ImageDraw, ImageFont
ROOT=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..")
def font(s,b=False):
    p="/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if b else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    return ImageFont.truetype(p,s) if os.path.exists(p) else ImageFont.load_default()
def hx(c): return tuple(int(c[i:i+2],16) for i in (1,3,5))
def frame(t=0.0):
    W,H=1200,750; img=Image.new("RGB",(W,H),BG); d=ImageDraw.Draw(img,"RGBA")
    for y in range(H):
        d.line([(0,y),(W,y)],fill=tuple(int(BG[i]+(BG2[i]-BG[i])*y/H) for i in range(3)))
    for cx,cy,r,col in GLOWS: d.ellipse([cx-r,cy-r,cx+r,cy+r],fill=hx(col)+(42,))
    d.rounded_rectangle([48,34,640,92],28,fill=(255,255,255,18),outline=(255,255,255,50))
    d.text((72,49),TITLE,font=font(25,True),fill=(255,250,240))
    for i,lab in enumerate(["EN","PT","ES"]):
        x=930+i*72; d.rounded_rectangle([x,34,x+60,92],28,fill=hx(ACCENT) if i==0 else (255,255,255,20))
        d.text((x+16,50),lab,font=font(20,True),fill=(20,14,6) if i==0 else (240,235,225))
    d.text((52,112),HEADLINE,font=font(31,True),fill=(255,252,246))
    hero(d,t)
    for i,(lab,val) in enumerate(CARDS):
        y=180+i*132; d.rounded_rectangle([790,y,1152,y+112],28,fill=(255,255,255,18),outline=(255,255,255,48))
        d.text((818,y+18),lab,font=font(18,True),fill=hx(ACCENT)); d.text((818,y+48),val,font=font(36,True),fill=(255,255,255))
    return img

BG=(11,7,20); BG2=(26,12,44); ACCENT="#e879f9"; TITLE="ARA 1299 · Supreme Work Hub"; HEADLINE="100 agents · rainbow catalog 12xx"
GLOWS=[(120,90,260,"#7c3aed"),(1080,640,280,"#0891b2"),(620,760,240,"#be185d")]
CARDS=[("AGENTS / AGENTES","100"),("THEMES / TEMAS","21"),("RANGE / FAIXA","1200–1299")]
RAINBOW=["#f43f5e","#f97316","#facc15","#a3e635","#22c55e","#2dd4bf","#22d3ee","#38bdf8","#818cf8","#c084fc","#e879f9"]
def hero(d,t):
    d.rounded_rectangle([48,170,752,692],32,fill=(255,255,255,14),outline=(255,255,255,50),width=2)
    for i,c in enumerate(RAINBOW):
        r=300-i*24; d.arc([400-r,470-r,400+r,470+r],180,360,fill=hx(c)+(235,),width=15)
    d.text((330,452),"100",font=font(76,True),fill=(255,255,255))
    d.text((306,536),"ARA 12xx",font=font(28,True),fill=hx(ACCENT))
    names=["Vendas","Estoque","Logística","Equipes","Preços","Marketing","Lojas","Hub"]
    for i,nm in enumerate(names):
        x=84+(i%4)*164; y=596+(i//4)*44; c=RAINBOW[i%len(RAINBOW)]
        d.rounded_rectangle([x,y,x+150,y+36],18,fill=(255,255,255,16),outline=hx(c)+(220,),width=2)
        d.text((x+14,y+8),nm,font=font(17,True),fill=(245,241,255))
    sx=84+int(560*t); d.ellipse([sx-9,196,sx+9,214],fill=(255,255,255))

def main():
    os.makedirs(os.path.join(ROOT,"assets"),exist_ok=True)
    frame(0.35).save(os.path.join(ROOT,"assets","print.png"))
    fr=[frame(i/11) for i in range(12)]
    fr[0].save(os.path.join(ROOT,"assets","demo.gif"),save_all=True,append_images=fr[1:],duration=140,loop=0)
    print("assets ok")
if __name__=="__main__": main()
