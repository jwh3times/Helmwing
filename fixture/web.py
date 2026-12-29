def render(transfer, actor, may_approve):
    if transfer['state'] == 'pending' and may_approve and actor != transfer['requester']:
        return '<button>Approve</button>'
    return '<span>Pending</span>'
