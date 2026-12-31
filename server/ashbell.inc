location ^~ /ashbell/api/v1/ {
    client_max_body_size 8k;
    proxy_set_header X-Real-IP $remote_addr;
    proxy_set_header Host $host;
    proxy_pass http://127.0.0.1:18647;
    access_log off;
    add_header Cache-Control no-store always;
}
