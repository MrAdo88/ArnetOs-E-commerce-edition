"""Browser acceptance for the live rig; run with Python Playwright, Pillow and NumPy."""
from playwright.sync_api import sync_playwright
import subprocess,time,atexit,pathlib,json,os,tempfile
from PIL import Image
import numpy as np
root=pathlib.Path(__file__).resolve().parents[1]
out=pathlib.Path(os.environ.get('ARNET_AVATAR_EVIDENCE',tempfile.mkdtemp(prefix='aria25d-')))
out.mkdir(parents=True,exist_ok=True)
server=subprocess.Popen(['node_modules/.bin/vite','--host','127.0.0.1'],cwd=root,stdout=open(out/'vite.log','w'),stderr=subprocess.STDOUT)
atexit.register(server.terminate)
from urllib.request import urlopen
for _ in range(60):
    if server.poll() is not None: raise RuntimeError('Vite stopped before startup')
    try:
        with urlopen('http://127.0.0.1:1420',timeout=1): break
    except OSError: time.sleep(.25)
else: raise TimeoutError('Vite did not become ready')
url='http://127.0.0.1:1420'
init="""window.drawTimes=[];window.textureCount=[0,0];window.bufferCount=[0,0];
const gl=WebGLRenderingContext.prototype;
for(const [method,key,idx] of [['createTexture','textureCount',0],['deleteTexture','textureCount',1],['createBuffer','bufferCount',0],['deleteBuffer','bufferCount',1]]){const fn=gl[method];gl[method]=function(...args){window[key][idx]++;return fn.apply(this,args)}}
const draw=gl.drawArrays;gl.drawArrays=function(...args){if(this.canvas.closest('[aria-label="ARIA"],figure'))window.drawTimes.push(performance.now());return draw.apply(this,args)};"""
def sample(pg):
 pg.evaluate('window.drawTimes=[]');pg.wait_for_timeout(6500)
 ts=pg.evaluate('window.drawTimes');dt=np.diff(ts)
 assert len(dt)>5,('no draws',len(dt))
 return dict(intervals=len(dt),fps=round(1000/dt.mean(),1),mean_ms=round(dt.mean(),2),p95_ms=round(np.percentile(dt,95),2))
with sync_playwright() as pw:
 b=pw.chromium.launch(executable_path=os.getenv('ARNET_CHROMIUM') or None,args=os.getenv('ARNET_CHROMIUM_ARGS','').split())
 pg=b.new_page(viewport={'width':1440,'height':1000})
 pg.set_default_timeout(10000);pg.add_init_script(init);errors=[];pg.on('pageerror',lambda e:errors.append(str(e)))
 pg.goto(url+'/tests/aria25d-preview.html');pg.wait_for_function("document.querySelector('canvas').style.opacity==='1'");pg.wait_for_timeout(400)
 assert pg.locator('#poster').get_attribute('src') == '/aria25d/room.webp', 'animated mode must render a fixed room behind a transparent canvas'
 assert pg.locator('canvas').evaluate("c=>c.getContext('webgl').getContextAttributes().alpha") is True, 'WebGL foreground must retain transparency'
 fig=pg.locator('figure')
 fig.screenshot(path=str(out/'idle.png'))
 pg.get_by_text('Denken',exact=True).click();pg.wait_for_timeout(650);fig.screenshot(path=str(out/'thinking.png'))
 a=np.array(Image.open(out/'idle.png').convert('RGB'));c=np.array(Image.open(out/'thinking.png').convert('RGB'));mask=np.zeros(a.shape[:2],bool);mask[20:315,4:68]=True;mask[55:320,390:435]=True
 bg=int(np.any(a[mask]!=c[mask],axis=-1).sum())
 assert bg==0,('background moved',bg)
 assert np.abs(a.astype(float)-c).mean()>0.5
 pg.get_by_text('Beluister ARIA').click();pg.wait_for_function("document.getElementById('status').textContent==='spreekt'");pg.wait_for_timeout(500);fig.screenshot(path=str(out/'speaking.png'))
 pg.wait_for_function("document.getElementById('status').textContent==='rust'")
 pg.get_by_text('Werken',exact=True).click();pg.wait_for_timeout(650);assert float(pg.locator('#arm').evaluate('e=>e.style.opacity'))>.9;fig.screenshot(path=str(out/'working.png'))
 pg.get_by_text('Rust',exact=True).click();pg.wait_for_timeout(500)
 preview=sample(pg);print('PREVIEW',preview,flush=True)
 pg.locator('figure').evaluate("e=>e.style.display='none'");pg.wait_for_timeout(200);pg.evaluate('window.drawTimes=[]');pg.wait_for_timeout(250);assert not pg.evaluate('window.drawTimes');pg.locator('figure').evaluate("e=>e.style.display=''");pg.emulate_media(reduced_motion='reduce');pg.wait_for_timeout(200);assert pg.locator('canvas').evaluate('e=>e.style.opacity')=='0';pg.evaluate('window.drawTimes=[]');pg.wait_for_timeout(300);assert not pg.evaluate('window.drawTimes')
 pg.emulate_media(reduced_motion='no-preference');pg.goto(url)
 pg.evaluate("localStorage.setItem('arnet.aria.renderer.v1','2.5d')");pg.reload();pg.wait_for_timeout(500)
 canvas=pg.locator('span[aria-label="ARIA"] canvas:visible').first
 print('app avatars',pg.locator('span[aria-label="ARIA"]').count(), pg.locator('canvas').count(),flush=True)
 canvas.wait_for();pg.wait_for_function("""Array.from(document.querySelectorAll('span[aria-label="ARIA"] canvas')).some(c=>c.offsetWidth && c.style.opacity==='1')""");pg.wait_for_timeout(500)
 pg.screenshot(path=str(out/'ARNET-dashboard.png'))
 stats=sample(pg)
 info=canvas.evaluate("""c=>{let g=c.getContext('webgl'),x=g.getExtension('WEBGL_debug_renderer_info');return {resolution:c.width,renderer:g.getParameter(x.UNMASKED_RENDERER_WEBGL)}}""")
 pg.evaluate("localStorage.setItem('arnet.aria.renderer.v1','2d');window.dispatchEvent(new Event('arnet:aria-renderer'))")
 pg.wait_for_timeout(180);assert pg.locator('span[aria-label="ARIA"] canvas').count()==0
 resources=pg.evaluate('[textureCount,bufferCount]');assert all(a==b for a,b in resources),resources;print('resources after 2D',resources,flush=True)
 pg.evaluate("localStorage.setItem('arnet.aria.renderer.v1','3d');window.dispatchEvent(new Event('arnet:aria-renderer'))")
 pg.locator('.aria-avatar').first.wait_for(state='attached')
 pg.evaluate("localStorage.setItem('arnet.aria.renderer.v1','2.5d');window.dispatchEvent(new Event('arnet:aria-renderer'))")
 pg.wait_for_timeout(500)
 pg.wait_for_function("""Array.from(document.querySelectorAll('span[aria-label="ARIA"] canvas')).some(c=>c.style.opacity==='1')""")
 canvas.evaluate("c=>c.getContext('webgl').getExtension('WEBGL_lose_context').loseContext()");pg.wait_for_timeout(250);assert canvas.evaluate('e=>e.style.opacity')=='0'
 pg.set_viewport_size({'width':390,'height':844});pg.get_by_role('button',name='Gesprek en agents openen').click();pg.locator('.rail.drawer').wait_for()
 drawer=pg.locator('.rail.drawer')
 drawer.locator('span[aria-label="ARIA"] canvas').wait_for()
 drawer.get_by_role('tab',name='Agents',exact=False).first.click();drawer.get_by_role('button',name='Balk sluiten').click()
 assert pg.locator('.rail.drawer').count()==0
 report={'preview':preview,'resource_counts':resources,'mobile_drawer':True,'dashboard':stats,'renderer':info,'background_pixels':int(mask.sum()),'changed_background':bg,'browser':b.version,'page_errors':errors}
 assert not errors,errors
 print(json.dumps(report),flush=True);(out/'qa.json').write_text(json.dumps(report,indent=2))
 b.close()
