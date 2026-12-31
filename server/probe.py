"""Smoke test with a disposable account. Never prints credentials or profile data."""
import json, secrets, time, uuid, sys, urllib.request, urllib.error
base=sys.argv[1].rstrip('/')+'/ashbell/api/v1/'
assert base.startswith(('http://127.0.0.1:', 'https://150.158.83.85/'))
name="qa"+secrets.token_hex(8)
auth=dict(username=name,password=secrets.token_urlsafe(24))
blank="AB2 0 0 0 0 0 0 0 0 0\n"
initial="AB2 1 0 1 0 0 0 0 0 0\n"
won="AB2 2 1 1 0 1 0 0 0 0\n"
def call(path,body,token=None,code=200):
    req=urllib.request.Request(base+path,method="PUT" if path=="progress" else "POST",headers={"Content-Type":"application/json"},data=json.dumps(dict(requestId=str(uuid.uuid4()),timestamp=int(time.time()*1000),request=body)).encode())
    if token:req.add_header("Authorization","Bearer "+token)
    try: response=urllib.request.urlopen(req,timeout=10)
    except urllib.error.HTTPError as e:response=e
    value=json.load(response)
    assert value["code"]==code,(path, value["code"])
    return value["data"]
print(name,flush=True)
one=call("users",dict(auth,progress=initial))
assert one["progress"]==initial
call("users",dict(auth,progress=blank),code=10001)
call("sessions",dict(auth,password=secrets.token_urlsafe(16)),code=10002)
two=call("sessions",auth)
assert one["token"]!=two["token"]
call("progress",dict(version=1,progress=blank),two["token"],10003)
call("progress",dict(version=1,progress=won.replace("AB2 2","AB2 201")),one["token"],10004)
assert call("progress",dict(version=1,progress=won),one["token"])["version"]==2
call("progress",dict(version=1,progress=initial),two["token"],10003)
three=call("sessions",auth)
assert three["progress"]==won and three["version"]==2
for client in (one,two,three):
    call("sessions/logout",{},client["token"])
    call("progress",dict(version=2,progress=won),client["token"],401)
print("registration, import, sign-in, sync, conflicts, validation, logout OK")
