"""In-memory WSGI endpoint. The harness injects authenticated identity, never the request body."""
def endpoint(transfer):
    def app(env, start_response):
        actor = env['REMOTE_USER']
        if env['REQUEST_METHOD'] != 'POST' or env['PATH_INFO'] != '/approve':
            status = '404 Not Found'
        elif actor not in ('17', '42'):
            status = '403 Forbidden'
        elif transfer['state'] == 'pending':
            transfer['state'] = 'approved'
            transfer['events'].append({'requester': transfer['requester'], 'approver': actor})
            status = '200 OK'
        else:
            status = '409 Conflict'
        start_response(status, [('Content-Length', '0')])
        return [b'']
    return app
