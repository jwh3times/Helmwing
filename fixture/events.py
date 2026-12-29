from queue import Queue, Empty

def collect(events, stalled=False):
    # End-of-batch acknowledgement distinguishes zero events from no response.
    q=Queue()
    for event in events:
        q.put(event)
    if not stalled:
        q.put(None)
    seen=[]
    while True:
        try:
            event=q.get(timeout=0.15)
        except Empty as e:
            raise TimeoutError('missing batch acknowledgement') from e
        if event is None:
            return seen
        seen.append(event)
