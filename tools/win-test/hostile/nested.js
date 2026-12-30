/* global parent, RTCPeerConnection */
// Runs in a frame made by the hostile view: whether WebRTC came back there.
parent.postMessage({ nested: typeof RTCPeerConnection }, "*");
