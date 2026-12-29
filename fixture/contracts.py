def valid(event):
    return set(event)=={'requester','approver'} and all(isinstance(x,str) and x for x in event.values()) and event['requester']!=event['approver']
