Nexis Docker Cheatsheet
====

## Commands

### Build image

(Local dev) Software mode

`docker build -f sw.Dockerfile -t nexis:dev .`

(Local dev) Hardware mode

`docker build -f hw.Dockerfile --build-arg SGX_SPID='SGX_SPID' --build-arg SGX_IAS_API_KEY='SGX_IAS_API_KEY' -t nexis:dev .`

### Run container

Hardware mode

`docker run -ti --device /dev/sgx/enclave --device /dev/sgx/provision --name nexis -d -p 9944:9944 -p 30333:30333 -v $(pwd)/data:/root/data nexis:dev`

Software mode

`docker run -ti --name nexis -d -p 8080:8080 -p 30333:30333 -v $(pwd)/data:/root/data nexis:dev`

### Start & stop container

`docker start nexis`

`docker stop nexis`

### Remove container

`docker kill nexis && docker rm nexis`

### Show outputs

`docker attach --sig-proxy=false nexis`

### Run shell

`docker exec -it nexis bash`

### Clean up

`docker image prune`

## Notes

- Modify `dockerfile.d/startup.sh` to suit your needs, you have to rebuild image after change it.
- By default, restart will purge chain, you can disable this behavior in `dockerfile.d/startup.sh`
- Proxy and other Systemd related <https://docs.docker.com/config/daemon/systemd/>
