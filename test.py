import socket
import threading

def client(thread_id):
    s = socket.socket()
    s.connect(('127.0.0.1', 6380))

    key = f"key{thread_id}"
    val = f"val{thread_id}"

    # SET
    s.sendall(f"SET {key} {val}\n".encode())
    print(f"Thread {thread_id} SET: {s.recv(1024).decode().strip()}")

    # GET it back
    s.sendall(f"GET {key}\n".encode())
    print(f"Thread {thread_id} GET: {s.recv(1024).decode().strip()}")

    s.close()

threads = [threading.Thread(target=client, args=(i,)) for i in range(64)]
for t in threads: t.start()
for t in threads: t.join()