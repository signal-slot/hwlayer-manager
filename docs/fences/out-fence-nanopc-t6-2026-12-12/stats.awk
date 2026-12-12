function kv(k,  i,a){for(i=1;i<=NF;i++){split($i,a,"=");if(a[1]==k)return a[2]};return ""}
/^out_fence_timing frame=/{
 f=kv("frame"); if(f==0){print "frame0", $0; next}
 d1[++n]=kv("t_flip_readable_ns")-kv("t_flip_kernel_ns")   # event wakeup minus kernel vblank ts
 d2[n]=kv("t_flip_readable_ns")-kv("t_commit_ns")          # commit -> flip
 d3[n]=kv("t_release_readable_ns")-kv("t_fence_readable_ns")
 s=kv("sequence"); if(prev!="" && s-prev!=1) skips++; prev=s
 if(kv("release_fence")=="yes") rel++
}
function st(name,arr,  i,m,tmp){m=n; for(i=1;i<=m;i++)tmp[i]=arr[i]; asort(tmp); printf "%s count=%d min=%d median=%d max=%d\n",name,m,tmp[1],tmp[int(m/2)+1],tmp[m]}
END{st("flip_wakeup_minus_kernel_vblank_ns",d1); st("commit_to_flip_wakeup_ns",d2); st("release_minus_fence_ns",d3); print "sequence_gaps(frames>=2)="skips+0, "release_yes="rel}
