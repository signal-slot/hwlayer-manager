EXPECT = {
    "testonly format=RG16": "addfb=ok commit=ok",
    "testonly format=XB24": "addfb=ok commit=ok",
    "pitch step=base": "commit=ok",
    "pitch step=wide testonly=0 allow_modeset=0": "commit=EINVAL",
    "alpha format=AR24": "commit=ok",
}
