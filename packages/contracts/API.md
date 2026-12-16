# Workbench IPC v1
invoke('workbench',{action,args}) returns JSON, failures reject with string. Backend injects opId, instance, project, version for Blender. Any write must include version and approved:true (UI confirm) except save. Optional permission 'auto' or 'read' via preferences. One project at a time in UI.
## Blender addon
Blender --factory-startup --disable-autoexec [existing .blend] --python <addon>/bridge.py -- <absolute sessionDir> <instanceUUID> <absolute project/main.blend> (if no existing .blend, create empty file there). File protocol sessionDir/in/<opId>.json atomically renamed by Rust containing {opId,instance,action,args}, Python writes sessionDir/out/<opId>.json atomically {ok:true,data:any} or {ok:false,error:string}. in/out precreated. Reject mismatched session or file. Python handles version (args.version integer) validate writes. UI uses following actions directly.
- state {} => {frame,start,end,fps,width,height,version,dirty:boolean,camera:string,cameras:string[],lens:number,selected:null|{id:string,name:string},shading:string,instance:string,...}
- seek {frame}, select {view,x,y}, navigate {view,mode:'orbit'|'pan'|'zoom'|'walk',dx,dy,dz?}, shade {view,shading:'SOLID'|'MATERIAL'|'WIREFRAME'|'RENDERED'}, views {mode:'scene'|'camera'|'dual'}, all => {}. view='scene'|'camera', xy normalized top-left, dx dy in pixels, zoom dy=wheel delta. Contact each other on gizmo/walk etc.
- capture {view,frame} => {path,frame,view,version,camera,selected,instance,...}, path absolute png in sessionDir, Rust copies to assets and adds dataUrl; agent gets metadata.
- path {} => {samples:[{frame,position:number[],rotation:number[],lens:number}],keys:{position:number[],rotation:number[],lens:number[]},...}; pose {} => {position,rotation,lens,...}
- writes: move {id,delta:[x,y,z]}, delete {id}, undo {}, camera {name?,lens?,width?,height?,...}, apply {operations:object[]}. save {} saves main.blend, snapshot {path} saves copy to Rust-provided absolute new .blend, returns {dependencies:string[]} of external files. shutdown {} quits. Addon and UI please append any shared adjustments here.
- `invoke<ArrayBuffer>('viewport',{view,generation})` returns an empty buffer when there is no newer frame, otherwise a WB03 packet. The UI supplies the highest displayed generation for this source. All three components (Blender bridge, Rust host, desktop UI) must use the same protocol.

### WB03 viewport packets

The fixed 648-byte little-endian header is followed by exactly `width * height * 4` bytes of top-down RGBA8. Python packs it with `<IIIi4sI48s256s8sII48s256s`. All string slots except the magic are NUL-padded. No paths, user secrets or model responses are present.

| Offset | Type | Meaning |
| ---: | --- | --- |
| 0 | u32 | Monotonic generation in the active Blender instance. Zero means no committed frame. |
| 4, 8 | u32, u32 | Pixel width and height |
| 12 | i32 | Evaluated Blender frame |
| 16 | 4 ASCII bytes | WB03 |
| 20 | u32 | Workbench scene version |
| 24 | 48 ASCII bytes | Paired instance identifier |
| 72 | 256 UTF-8 bytes | Active camera name, empty when absent |
| 328 | 8 ASCII bytes | scene or camera |
| 336, 340 | u32, u32 | Evaluation epoch, request sequence |
| 344 | 48 ASCII bytes | Workbench project UUID |
| 392 | 256 UTF-8 bytes | Stable camera identity |

On Windows the producer writes to the 64 MiB local mapping `Local\WB.<session-directory-name>.<view>`, protected by the matching `.lock` mutex. If unavailable or when `WB_FRAMEBUS=files`, the same packet replaces `sessionDir/<view>.rgba` atomically. Rust rejects unknown magic, invalid bounds and old sequences. The UI also requires matching instance, version, camera, source view and current target frame. During playback it can retain the last acknowledged frame while seeking the next one. Legacy unbound data cannot reach the live canvas. The low-frequency JSON capture command returns its own frozen metadata and PNG. It must be validated independently.

Run `python packages/blender-addon/tests/stale.py` to record actual frames in a disposable Kitchen A session and replay them out of order through the UI validator. Repeat under `WB_FRAMEBUS=files` to exercise the fallback. This does not send a model request.
## R10 synchronized presentation
The playback command sends one evaluation at a time and only retains the latest pending goal. A paired preview must have matching instance, project, version, camera identity, epoch, request and evaluated frame. The producer tags both pictures after frame_set. The host validates the producer headers before returning the pair. WebView2 receives a read-only shared buffer when supported, otherwise the binary IPC path carries the same bytes. Release each buffer after copying the pixels. A single presentation updates both canvases and frame labels. Pause uses the last painted frame. An explicit seek supersedes an old request. Wait for confirmed alignment before capturing.
User focal length changes are scoped transactions via lens_begin, lens_preview, lens_commit and lens_cancel. The normal write policy still applies to agent proposals. Read-only projects cannot commit lens changes.
## Rust
- bootstrap {} => {blender:string,blenders:string[],ffmpeg:boolean,projects:Project[],project:Project|null,prefs:object,visible:boolean}. Project={id,name,path,doc:object}, doc is UI-owned entire persistent state JSON including sessions assets drafts etc. prefs {prefs:object}, persist {id,doc:object} => {}. open {path?:string,id?:string,name?:string,blender?:string,sample?:boolean} => Project. path imports copy, id opens existing, neither=new; save_as {path} exports copy. visible {show:boolean}, forget {id}.
- import {path:string,time?:number} OR {dataUrl:string,name:string} => {path,name,dataUrl?:string,hash:string}, video via time seconds extracts PNG.
- agent_status {} => {installed,loggedIn,models:string[],mcp:boolean,skills:string[],version,claude:boolean,error?}, agent_start {agent:'codex'|'claude',text,images:string[],thread?:string,model?:string,effort?:string,scene:object} => {}. scene includes refs/metadata. agent_poll {} => {state:'running'|'done'|'error'|'stopped'|'idle',text:string,thread?:string,events:string[],operations:object[]}, agent_stop {}. Present proposal + explicit approval then apply with original version.
- enqueue {width,height,fps,start,end,format:'mp4'|'mov'|'png',engine:'CYCLES'|'BLENDER_EEVEE'|'BLENDER_WORKBENCH',samples,denoise:boolean,name,folder?:string,camera:string,frames?:number[] (test frames),...} => Job; jobs {} => Job[] where Job={id,project:string,name,state:'queued'|'rendering'|'pausing'|'paused'|'encoding'|'done'|'error'|'cancelled',completed:number,total:number,path:string,error?:string,settings:object,preview?:string(dataUrl)}. job {id,command:'start'|'pause'|'cancel'|'remove'|'play'|'folder'} => {}.
## Addon extensions
- state adds objects:[{id,name,type,position,dimensions}], constraints:string[], fov (degrees), projection, sensor (mm), clipStart, clipEnd, shiftX, shiftY, dof:boolean, aperture, focusDistance, position, rotation, gizmo:null|{center:[u,v],x:[u,v],y:[u,v],z:[u,v],size:meters}. Gizmo valid on scene only, projected normalized top-left; move delta world meters. Rotation = XYZ radians. navigate mode walk dx=look right px,dy=look down px,dz=forward meters,right=strafe meters,up=rise meters, phase?='start'|'cancel'|'confirm'. Pan and orbit in px, zoom wheelDelta positive out. Independent scene pose in memory. pose {view:'scene'|'camera'} returns extrinsics + lens. seek rounds, valid [start,end]. frames published on redraw only. Capture enforces current frame, wait response before changing.
- camera {name? (existing activates), create?:string (new from scene view), duplicate?:string (clone active), rename?:string, position?,rotation?,lens?,width?,height?,fps?,start?,end?,projection?,sensor?,clipStart?,clipEnd?,shiftX?,shiftY?,dof?,aperture?,focusDistance?,keys?:[{frame,position?,rotation?,lens?}]}
- apply {version,operations:[{op:'material',id,color:[r,g,b],roughness?:number},{op:'move',id,delta:[x,y,z]},{op:'delete',id},{op:'create',type:'cube'|'cylinder'|'sphere'|'plane'|'point'|'area'|'camera',name,position:[x,y,z],dimensions?:[x,y,z],rotation?:[rx,ry,rz],color?:[r,g,b],roughness?,energy?,lens?},{op:'camera',...camera},{op:'lift',start:int,end:int,peak:int,dz:number}]}. coords meters, radians XYZ, camera looks down -Z with Y up, RGB 0..1 linear.
